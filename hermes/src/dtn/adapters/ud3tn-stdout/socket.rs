use bytes::BytesMut;
use prost::Message;
use std::io;
use tokio::net::UnixStream;
use tracing::info;

use crate::dtn::adapters::ud3tn::{errors::Ud3tnError, proto::aap2};

/// TODO: Possible improvements:
/// Make a single macro for read_msg and read_response.
/// Handle ConnectionRefused error/no such socket file found.
///
/// Note that here I do the message framing myself. tokio has features to handle it. They are
/// more readable (hidden loops), but also less performant (due to larger abstractions). I have to
/// look into it
/// I could implement the Protobuf messages as tokio codecs LengthDelimitedCodec, for tokio to take
/// care of framing, decoding... Also see tokio's AsyncReadExt and AsyncWriteExt traits.

/// The initial byte sent before the Welcome message
pub const INIT_BYTE: u8 = 0x2F;

//
pub(super) enum SendableMessage {
    AapMessage(aap2::AapMessage),
    AapResponse(aap2::AapResponse),
}

/// Try to read the initial AAPv2 byte from the UNIX socket stream
pub(super) async fn read_initial_byte(stream: &mut UnixStream) -> Result<u8, Ud3tnError> {
    loop {
        stream.readable().await?;

        let mut buf = [0; 1];
        match stream.try_read(&mut buf) {
            Ok(0) => break,
            Ok(1) => return Ok(buf[0]),
            Ok(_) => {
                return Err(Ud3tnError::ProtoDecodeError(
                    "Expected to read exactly one byte, read more".to_string(),
                ));
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(Ud3tnError::ProtoDecodeError(
        "Failed to read initial byte".to_string(),
    ))
}

/// Try to read a Protobuf varint from the UNIX socket stream
/// Used to get the length of the Protobuf message that follows
pub(super) async fn read_varint(stream: &mut UnixStream) -> Result<u64, Ud3tnError> {
    let mut value: u64 = 0; // The final (accumulated) value of the varint
    let mut shift = 0; // how many bits we’ve already filled

    //TODO: Could make this loop into a while, stopping on the condition that follows right below.
    loop {
        if shift >= 64 {
            return Err(Ud3tnError::ProtoDecodeError(
                "Varint exceeds 10 bytes / 64 bits".to_string(),
            ));
        }

        stream.readable().await?;

        let mut byte = [0u8; 1];
        match stream.try_read(&mut byte) {
            Ok(0) => {
                return Err(Ud3tnError::ProtoDecodeError(
                    "Unexpected EOF while reading varint".to_string(),
                ));
            }
            Ok(1) => {
                info!("read varint byte: {}", byte[0]);
                let b = byte[0];
                // merge the 7 varint payload bits into the accumulating value
                value |= ((b & 0x7F) as u64) << shift;

                // MSB (non-payload bit) clear indicates last byte of varint
                if b & 0x80 == 0 {
                    return Ok(value);
                }

                shift += 7;
                continue;
            }
            Ok(_) => {
                return Err(Ud3tnError::ProtoDecodeError(
                    "Expected to read exactly one byte for varint".to_string(),
                ));
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Try to read an AAPv2 AAPMessage from the UNIX socket stream, given its length
/// Used to read Welcome and Link messages
pub(super) async fn read_msg(
    stream: &mut UnixStream,
    msg_len: u64,
) -> Result<aap2::AapMessage, Ud3tnError> {
    loop {
        stream.readable().await?;

        let mut buf = vec![0; msg_len as usize]; // Message buffer

        //TODO: Search what happens if it loops, like becomes unreadable while parsing the message.
        //I suppose it would break/not work anymore.
        match stream.try_read(&mut buf) {
            Ok(0) => break,
            //TODO: Maybe log the length read?
            Ok(_n) => match aap2::AapMessage::decode(&buf[..]) {
                Ok(msg) => {
                    match msg.msg {
                        // Message must only be Welcome or Link
                        Some(aap2::aap_message::Msg::Welcome(welcome_msg)) => {
                            return Ok(aap2::AapMessage {
                                msg: Some(aap2::aap_message::Msg::Welcome(welcome_msg)),
                            });
                        }
                        Some(aap2::aap_message::Msg::Link(link_msg)) => {
                            return Ok(aap2::AapMessage {
                                msg: Some(aap2::aap_message::Msg::Link(link_msg)),
                            });
                        }
                        _ => {
                            return Err(Ud3tnError::ProtoDecodeError(
                                "Expected AAPMessage to be Welcome or Link".to_string(),
                            ));
                        }
                    }
                }
                Err(e) => {
                    return Err(Ud3tnError::ProtoDecodeError(format!(
                        "Failed to decode AAP message: {e}"
                    )));
                }
            },
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                continue;
            }
            Err(e) => {
                return Err(e.into());
            }
        }
    }
    Err(Ud3tnError::ProtoDecodeError(
        "Failed to decode AAP message".to_string(),
    ))
}

/// Try to read an AAPv2 AAPResponse from the UNIX socket stream, given its length
/// Used to read the AAP response
pub(super) async fn read_response(
    stream: &mut UnixStream,
    msg_len: u64,
) -> Result<aap2::AapResponse, Ud3tnError> {
    loop {
        stream.readable().await?;

        let mut buf = vec![0; msg_len as usize];

        match stream.try_read(&mut buf) {
            Ok(0) => break,
            Ok(_n) => match aap2::AapResponse::decode(&buf[..]) {
                Ok(msg) => {
                    return Ok(aap2::AapResponse {
                        response_status: msg.response_status,
                    });
                }
                Err(e) => {
                    return Err(Ud3tnError::ProtoDecodeError(format!(
                        "Failed to decode AAP response: {e}"
                    )));
                }
            },
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                continue;
            }
            Err(e) => {
                return Err(e.into());
            }
        }
    }
    Err(Ud3tnError::ProtoDecodeError(
        "Failed to decode AAP response".to_string(),
    ))
}

/// Try to write either an AAPv2 AAPMessage or AAPResponse in the UNIX socket stream
/// Used to send the ConnectionConfig, Link messages and Ack responses
pub(super) async fn send_msg(
    stream: &mut UnixStream,
    msg: SendableMessage,
) -> Result<(), Ud3tnError> {
    // Calculate message length and prefix it to the message
    let mut buf = BytesMut::new();

    match msg {
        SendableMessage::AapMessage(m) => {
            let len = prost::length_delimiter_len(m.encoded_len()) + m.encoded_len();
            buf.reserve(len);
            m.encode_length_delimited(&mut buf).map_err(|e| {
                Ud3tnError::ProtoEncodeError(format!("Failed to encode AAP message: {e}"))
            })?;
        }
        SendableMessage::AapResponse(r) => {
            let len = prost::length_delimiter_len(r.encoded_len()) + r.encoded_len();
            buf.reserve(len);
            r.encode_length_delimited(&mut buf).map_err(|e| {
                Ud3tnError::ProtoEncodeError(format!("Failed to encode AAP response: {e}"))
            })?;
        }
    }

    let data = buf.freeze();

    // Write the buffer to the socket
    let mut written = 0;
    while written < data.len() {
        stream.writable().await?;

        match stream.try_write(&data[written..]) {
            Ok(0) => {
                return Err(Ud3tnError::DtnSocketIoError("socket closed".to_string()));
            }
            Ok(n) => {
                written += n;
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

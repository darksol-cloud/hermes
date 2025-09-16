use bytes::BytesMut;
use prost::Message;
use std::io;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Mutex;
use tracing::info;

use super::{errors::Ud3tnError, proto::aap2};

/// Macro to read exactly the specified number of bytes from the stream, or return an error
macro_rules! read_exact_or_error {
    ($stream:expr, $buf:expr, $err_msg:expr) => {{
        $stream
            .lock()
            .await
            .read_exact($buf)
            .await
            .map_err(|e| match e.kind() {
                io::ErrorKind::UnexpectedEof => Ud3tnError::ProtoDecodeError($err_msg.to_string()),
                _ => e.into(),
            })
    }};
}

/// The initial byte that is always sent before the Welcome message
pub const INIT_BYTE: u8 = 0x2F;

/// Try to read the initial AAPv2 byte from the UNIX socket stream
pub(super) async fn read_initial_byte(
    stream: &mut Arc<Mutex<UnixStream>>,
) -> Result<u8, Ud3tnError> {
    let mut buf = [0; 1];
    read_exact_or_error!(stream, &mut buf, "Failed to read initial byte")?;
    Ok(buf[0])
}

/// Try to read a Protobuf varint from the UNIX socket stream
/// Used to get the length of the Protobuf message that follows in the stream
///
/// Loops until the whole varint is decoded. See protobuf's documentation for details.
/// NOTE: I couldn't find a public API in Prost for decoding varints directly, so I made this
pub(super) async fn read_varint(stream: &mut Arc<Mutex<UnixStream>>) -> Result<u64, Ud3tnError> {
    let mut value: u64 = 0; // The final (accumulated) value of the varint
    let mut shift = 0; // how many bits we’ve already filled

    loop {
        if shift >= 64 {
            return Err(Ud3tnError::ProtoDecodeError(
                "Varint exceeds 10 bytes / 64 bits".to_string(),
            ));
        }

        let mut byte = [0u8; 1];
        read_exact_or_error!(stream, &mut byte, "Unexpected EOF while reading varint")?;

        let b = byte[0];
        info!("read varint byte: {}", b);

        // Merge the 7 varint payload bits into the accumulating value
        value |= ((b & 0x7F) as u64) << shift;

        // MSB is non-payload bit: 0 indicates this is the last byte of the varint
        if b & 0x80 == 0 {
            return Ok(value);
        }

        shift += 7;
    }
}

/// Used to read either an AAPv2 AAPMessage or AAPResponse from the UNIX socket stream
async fn read_protobuf<T: Message + Default>(
    stream: &mut Arc<Mutex<UnixStream>>,
    msg_len: u64,
    validate: Option<fn(&T) -> Result<(), Ud3tnError>>,
    error_msg: &str,
) -> Result<T, Ud3tnError> {
    let mut buf = vec![0; msg_len as usize];
    read_exact_or_error!(stream, &mut buf, error_msg)?;

    let msg = T::decode(&buf[..])
        .map_err(|e| Ud3tnError::ProtoDecodeError(format!("Failed to decode message: {e}")))?;

    if let Some(validator) = validate {
        validator(&msg)?;
    }

    Ok(msg)
}

/// Try to read an AAPv2 AAPMessage from the UNIX socket stream, given its length
/// Used to read Welcome and Link messages
pub(super) async fn read_msg(
    stream: &mut Arc<Mutex<UnixStream>>,
    msg_len: u64,
) -> Result<aap2::AapMessage, Ud3tnError> {
    read_protobuf(
        stream,
        msg_len,
        Some(|msg: &aap2::AapMessage| match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(_)) => Ok(()),
            Some(aap2::aap_message::Msg::Link(_)) => Ok(()),
            _ => Err(Ud3tnError::ProtoDecodeError(
                "Expected AAPMessage to be Welcome or Link".to_string(),
            )),
        }),
        "Failed to decode AAP message",
    )
    .await
}

/// Try to read an AAPv2 AAPResponse from the UNIX socket stream, given its length
/// Used to read the AAP response
pub(super) async fn read_response(
    stream: &mut Arc<Mutex<UnixStream>>,
    msg_len: u64,
) -> Result<aap2::AapResponse, Ud3tnError> {
    read_protobuf(stream, msg_len, None, "Failed to decode AAP response").await
}

/// Wrapper enum for messages that are allowed to be sent over the AAPv2 UNIX socket
pub(super) enum SendableMessage {
    AapMessage(aap2::AapMessage),
    AapResponse(aap2::AapResponse),
}

impl SendableMessage {
    /// Encode the message to a buffer in length-delimited Protobuf format
    fn encode_to_buf(&self, buf: &mut BytesMut) -> Result<(), Ud3tnError> {
        match self {
            SendableMessage::AapMessage(m) => m.encode_length_delimited(buf).map_err(|e| {
                Ud3tnError::ProtoEncodeError(format!("Failed to encode AAP message: {e}"))
            }),
            SendableMessage::AapResponse(r) => r.encode_length_delimited(buf).map_err(|e| {
                Ud3tnError::ProtoEncodeError(format!("Failed to encode AAP response: {e}"))
            }),
        }
    }
}

/// Try to write either an AAPv2 AAPMessage or AAPResponse as Protobuf in the UNIX socket stream
/// Used to send the ConnectionConfig, Link messages and Ack responses
///
/// A bytes buffer is created, the message is encoded into it in protobuf format (length-prefixed),
/// then the buffer is written to the stream.
pub(super) async fn send_msg(
    stream: &mut Arc<Mutex<UnixStream>>,
    msg: SendableMessage,
) -> Result<(), Ud3tnError> {
    let mut buf = BytesMut::new();

    msg.encode_to_buf(&mut buf)?;

    stream
        .lock()
        .await
        .write_all(&buf)
        .await
        .map_err(|e| match e.kind() {
            io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset => {
                Ud3tnError::Ud3tnSocketIoError("Socket closed".to_string())
            }
            _ => e.into(),
        })
}

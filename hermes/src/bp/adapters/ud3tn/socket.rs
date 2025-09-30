use bytes::BytesMut;
use prost::Message;
use std::io;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Mutex;
use tracing::{error, trace};

use super::{errors::Ud3tnError, proto::aap2};

/// Macro to read exactly the specified number of bytes from the stream, or return an error
//TODO: Add timeout and/or use tokio codec for framed data reading/writing.
macro_rules! read_exact_or_error {
    ($stream:expr, $buf:expr, $err_msg:expr) => {{
        $stream.lock().await.read_exact($buf).await.map_err(|e| {
            error!("{}", $err_msg);
            match e.kind() {
                io::ErrorKind::UnexpectedEof => Ud3tnError::ProtoDecodeError($err_msg.to_string()),
                _ => e.into(),
            }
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
        trace!("reading the first byte of the varint...");
        if shift >= 64 {
            error!("Varint exceeds 10 bytes / 64 bits");
            return Err(Ud3tnError::ProtoDecodeError(
                "Varint exceeds 10 bytes / 64 bits".to_string(),
            ));
        }

        let mut byte = [0u8; 1];
        trace!("initialized the byte buffer: {:#?}", byte);
        trace!("reading the varint byte / trying to fill the 1 byte buffer.....:");
        read_exact_or_error!(stream, &mut byte, "Unexpected EOF while reading varint")?;
        trace!("here is read varint byte buffer: {:#?}", byte);

        let b = byte[0];

        // Merge the 7 varint payload bits into the accumulating value
        value |= ((b & 0x7F) as u64) << shift;
        trace!("here is the accumulated varint: {value}");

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
            _ => {
                error!("Expected AAPMessage to be Welcome or Link");
                Err(Ud3tnError::ProtoDecodeError(
                    "Expected AAPMessage to be Welcome or Link".to_string(),
                ))
            }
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

#[cfg(test)]
mod tests {
    use crate::bp::adapters::ud3tn::proto::aap2::ResponseStatus;

    use super::*;
    use prost::Message;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn make_streams() -> (Arc<Mutex<UnixStream>>, Arc<Mutex<UnixStream>>) {
        // Create a pair of connected streams for testing
        let (client, server) = UnixStream::pair().unwrap();
        (Arc::new(Mutex::new(client)), Arc::new(Mutex::new(server)))
    }

    #[tokio::test]
    async fn test_read_initial_byte_ok() {
        let (mut client, server) = make_streams();
        {
            let mut s = server.lock().await;
            s.write_all(&[INIT_BYTE]).await.unwrap();
        }

        let byte = read_initial_byte(&mut client).await.unwrap();
        assert_eq!(byte, INIT_BYTE);
    }

    #[tokio::test]
    async fn test_read_varint_single_byte() {
        let (mut client, server) = make_streams();
        {
            let mut s = server.lock().await;
            // varint = 150 (0x96 0x01)
            s.write_all(&[0x96, 0x01]).await.unwrap();
        }

        let val = read_varint(&mut client).await.unwrap();
        assert_eq!(val, 150);
    }

    #[tokio::test]
    async fn test_send_and_read_aap_message() {
        let (mut client, mut server) = make_streams();

        // Build a Welcome message
        let welcome = aap2::Welcome {
            node_id: "ipn:4.2".to_string(),
        };
        let msg = aap2::AapMessage {
            msg: Some(aap2::aap_message::Msg::Welcome(welcome.clone())),
        };

        // Send from client side
        let send_task = tokio::spawn(async move {
            send_msg(&mut client, SendableMessage::AapMessage(msg))
                .await
                .unwrap();
        });

        // Read from server side
        let recv_task = tokio::spawn(async move {
            let mut len_buf = [0u8; 1];
            {
                let mut s = server.lock().await;
                s.read_exact(&mut len_buf).await.unwrap();
            }
            let msg_len = len_buf[0] as u64;
            read_msg(&mut server, msg_len).await.unwrap()
        });

        let (_, received) = tokio::join!(send_task, recv_task);
        let received = received.unwrap();

        match received.msg.unwrap() {
            aap2::aap_message::Msg::Welcome(w) => {
                assert_eq!(w.node_id, "ipn:4.2");
            }
            _ => panic!("Expected Welcome message"),
        }
    }

    #[tokio::test]
    async fn test_send_and_read_response() {
        let (mut client, mut server) = make_streams();

        let response = aap2::AapResponse {
            response_status: ResponseStatus::Ack.into(),
            ..Default::default()
        };

        let send_task = tokio::spawn(async move {
            send_msg(&mut client, SendableMessage::AapResponse(response))
                .await
                .unwrap();
        });

        let recv_task = tokio::spawn(async move {
            let mut len_buf = [0u8; 1];
            {
                let mut s = server.lock().await;
                s.read_exact(&mut len_buf).await.unwrap();
            }
            let msg_len = len_buf[0] as u64;
            read_response(&mut server, msg_len).await.unwrap()
        });

        let (_, received) = tokio::join!(send_task, recv_task);
        let received = received.unwrap();

        assert_eq!(received.response_status, ResponseStatus::Ack.into());
    }

    // Now negative tests / unhappy/error path

    #[tokio::test]
    async fn test_read_initial_byte_eof() {
        let (mut client, server) = make_streams();
        drop(server);

        let err = read_initial_byte(&mut client).await.unwrap_err();
        match err {
            Ud3tnError::ProtoDecodeError(msg) => {
                assert!(msg.contains("Failed to read initial byte"));
            }
            _ => panic!("Expected ProtoDecodeError, got {err:?}"),
        }
    }

    #[tokio::test]
    async fn test_read_varint_eof_midway() {
        let (mut client, server) = make_streams();
        {
            let mut s = server.lock().await;
            // write only the first byte of a multi-byte varint
            s.write_all(&[0x96]).await.unwrap();
            s.shutdown().await.unwrap();
        }

        let err = read_varint(&mut client).await.unwrap_err();
        match err {
            Ud3tnError::ProtoDecodeError(msg) => {
                assert!(msg.contains("Unexpected EOF while reading varint"));
            }
            _ => panic!("Expected ProtoDecodeError, got {err:?}"),
        }
    }

    #[tokio::test]
    async fn test_read_msg_wrong_type() {
        let (mut client, server) = make_streams();

        // Encode a Response but try to read it as a Message
        let response = aap2::AapResponse {
            ..Default::default()
        };
        let mut buf = Vec::new();
        response.encode_length_delimited(&mut buf).unwrap();

        {
            let mut s = server.lock().await;
            s.write_all(&buf).await.unwrap();
        }

        // Extract length prefix manually
        let len = buf[0] as u64;

        let err = read_msg(&mut client, len).await.unwrap_err();
        match err {
            Ud3tnError::ProtoDecodeError(msg) => {
                assert!(msg.contains("Expected AAPMessage"));
            }
            _ => panic!("Expected ProtoDecodeError, got {err:?}"),
        }
    }

    #[tokio::test]
    async fn test_send_msg_broken_pipe() {
        let (mut client, server) = make_streams();

        // Drop server so client writes to closed socket
        drop(server);

        let response = aap2::AapResponse {
            ..Default::default()
        };

        let err = send_msg(&mut client, SendableMessage::AapResponse(response))
            .await
            .unwrap_err();

        match err {
            Ud3tnError::Ud3tnSocketIoError(msg) => {
                assert_eq!(msg, "Socket closed");
            }
            _ => panic!("Expected Ud3tnSocketIoError, got {err:?}"),
        }
    }
}

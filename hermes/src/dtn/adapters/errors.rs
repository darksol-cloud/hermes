use core::fmt;

/// uD3TN-specific errors
#[derive(Clone, Debug)]
pub enum Ud3tnError {
    InvalidSocketInitByte(u8),
    Ud3tnSocketIoError(String),
    ConnectionError(String),
    ProtoDecodeError(String),
    ProtoEncodeError(String),
    InvalidMessageType(String),
    InvalidLinkStatus(String),
    UnspecifiedLinkStatus,
}

impl fmt::Display for Ud3tnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ud3tnError::InvalidSocketInitByte(byte) => {
                write!(f, "Invalid socket initial byte: {}", byte)
            }
            Ud3tnError::Ud3tnSocketIoError(err) => {
                write!(f, "uD3TN socket I/O error: {}", err)
            }
            Ud3tnError::ConnectionError(err) => {
                write!(f, "Connection error: {}", err)
            }
            Ud3tnError::ProtoDecodeError(err) => {
                write!(f, "Protobuf decode error: {}", err)
            }
            Ud3tnError::ProtoEncodeError(err) => {
                write!(f, "Protobuf encode error: {}", err)
            }
            Ud3tnError::InvalidMessageType(msg_type) => {
                write!(f, "Invalid message type: {}", msg_type)
            }
            Ud3tnError::InvalidLinkStatus(status) => {
                write!(f, "Invalid link status: {}", status)
            }
            Ud3tnError::UnspecifiedLinkStatus => {
                write!(f, "Link status is Unspecified")
            }
        }
    }
}

impl From<std::io::Error> for Ud3tnError {
    fn from(err: std::io::Error) -> Self {
        Ud3tnError::Ud3tnSocketIoError(err.to_string())
    }
}

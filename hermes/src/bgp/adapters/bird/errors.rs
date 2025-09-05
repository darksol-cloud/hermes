use core::fmt;

/// uD3TN-specific errors
#[derive(Clone, Debug)]
pub enum BirdError {
    BirdSocketIoError(String),
    ConnectionError(String),
}

impl fmt::Display for BirdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BirdError::BirdSocketIoError(err) => {
                write!(f, "BIRD socket I/O error: {}", err)
            }
            BirdError::ConnectionError(err) => {
                write!(f, "Connection error: {}", err)
            }
        }
    }
}

impl From<std::io::Error> for BirdError {
    fn from(err: std::io::Error) -> Self {
        BirdError::BirdSocketIoError(err.to_string())
    }
}

use core::fmt;

/// uD3TN-specific errors
#[derive(Clone, Debug)]
pub enum BirdError {
    BirdSocketIoError(String),
    ConnectionError(String),
    BirdcReadingError(String),
    BirdcWritingError(String),
    BirdcParsingError(String),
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
            BirdError::BirdcReadingError(err) => {
                write!(f, "birdc reading error: {}", err)
            }
            BirdError::BirdcWritingError(err) => {
                write!(f, "birdc writing error: {}", err)
            }
            BirdError::BirdcParsingError(err) => {
                write!(f, "birdc Parsing error: {}", err)
            }
        }
    }
}

impl From<std::io::Error> for BirdError {
    fn from(err: std::io::Error) -> Self {
        BirdError::BirdSocketIoError(err.to_string())
    }
}

use core::fmt;

/// uD3TN-specific errors
#[derive(Clone, Debug)]
pub enum BirdError {
    BirdSocketIoError(String),
    BirdSocketError(String),
    ConnectionError(String),
    BirdcError(String),
    BirdcParsingError(String),
    BirdcReconfError(String),
    BirdConfError(String),
    BirdConfReadError(String),
    BirdConfWriteError(String),
    BirdConfDupRouteError(String),
    BirdConfMissingRouteError(String),
}

impl fmt::Display for BirdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BirdError::BirdSocketIoError(err) => {
                write!(f, "BIRD socket I/O error: {err}")
            }
            BirdError::BirdSocketError(err) => {
                write!(f, "BIRD socket error: {err}")
            }
            BirdError::ConnectionError(err) => {
                write!(f, "Connection error: {err}")
            }
            BirdError::BirdcError(err) => {
                write!(f, "Failed to parse birdc output: {err}")
            }
            BirdError::BirdcParsingError(err) => {
                write!(f, "Failed to parse birdc output: {err}")
            }
            BirdError::BirdcReconfError(err) => {
                write!(f, "Failed to run birdc configure: {err}")
            }
            BirdError::BirdConfError(err) => {
                write!(f, "BIRD config file error: {err}")
            }
            BirdError::BirdConfReadError(err) => {
                write!(f, "Failed to read BIRD config file: {err}")
            }
            BirdError::BirdConfWriteError(err) => {
                write!(f, "Failed to write to BIRD config file: {err}")
            }
            BirdError::BirdConfDupRouteError(err) => {
                write!(f, "Route already exists in BIRD config file: {err}")
            }
            BirdError::BirdConfMissingRouteError(err) => {
                write!(f, "Route not foudn in BIRD config file: {err}")
            }
        }
    }
}

impl From<std::io::Error> for BirdError {
    fn from(err: std::io::Error) -> Self {
        BirdError::BirdSocketIoError(err.to_string())
    }
}

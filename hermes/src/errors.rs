use core::fmt;

use crate::dtn::adapters::ud3tn::errors as ud3tn;

#[derive(Clone, Debug)]
pub enum DaemonError {
    ConfigFileNotFound(String),
    ConfigParsingError(String),
    ConfigValidationError(String),
    InitializationError(String),

    DtnError(DtnError),
}

impl fmt::Display for DaemonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DaemonError::ConfigFileNotFound(file) => {
                write!(f, "Configuration file not found: {}", file)
            }
            DaemonError::ConfigParsingError(msg) => {
                write!(f, "Configuration parsing error: {}", msg)
            }
            DaemonError::ConfigValidationError(msg) => {
                write!(f, "Configuration validation error: {}", msg)
            }
            DaemonError::InitializationError(msg) => {
                write!(f, "Initialization error: {}", msg)
            }
            DaemonError::DtnError(e) => {
                write!(f, "DTN error: {}", e)
            }
        }
    }
}

impl From<DtnError> for DaemonError {
    fn from(e: DtnError) -> Self {
        DaemonError::DtnError(e)
    }
}

#[derive(Clone, Debug)]
pub enum DtnError {
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),
    InvalidEidFormat(String),
    InvalidClaKind(String),
    InvalidClaAddress(String),
    InvalidClaFormat(String),

    Ud3tnError(ud3tn::Ud3tnError),
}

impl fmt::Display for DtnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DtnError::InvalidEidFormat(eid) => write!(f, "Invalid EID format: {}", eid),
            DtnError::InvalidUriScheme(scheme) => write!(f, "Invalid URI scheme: {}", scheme),
            DtnError::InvalidEidValue(value) => write!(f, "Invalid EID value: {}", value),
            DtnError::InvalidNodeNbr(node) => write!(f, "Invalid node number: {}", node),
            DtnError::InvalidServiceNbr(service) => {
                write!(f, "Invalid service number: {}", service)
            }
            DtnError::InvalidDemuxName(name) => write!(f, "Invalid demux name: {}", name),
            DtnError::InvalidClaKind(kind) => {
                write!(f, "Invalid CLA kind: {}", kind)
            }
            DtnError::InvalidClaAddress(address) => {
                write!(f, "Invalid CLA address: {}", address)
            }
            DtnError::InvalidClaFormat(format) => {
                write!(f, "Invalid CLA format: {}", format)
            }
            DtnError::Ud3tnError(e) => {
                write!(f, "UD3TN error: {}", e)
            }
        }
    }
}

impl From<ud3tn::Ud3tnError> for DtnError {
    fn from(e: ud3tn::Ud3tnError) -> Self {
        DtnError::Ud3tnError(e)
    }
}

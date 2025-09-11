use core::fmt;

use crate::bgp::adapters::bird::errors as bird;
use crate::dtn::adapters::ud3tn::errors as ud3tn;

#[derive(Clone, Debug)]
pub enum DaemonError {
    ConfigFileNotFound(String),
    ConfigParsingError(String),
    ConfigValidationError(String),
    InitializationError(String),
    DaemonStopped,

    DtnError(DtnError),
    BgpError(BgpError),
}

impl fmt::Display for DaemonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DaemonError::ConfigFileNotFound(file) => {
                write!(f, "Configuration file not found: {file}")
            }
            DaemonError::ConfigParsingError(msg) => {
                write!(f, "Configuration parsing error: {msg}")
            }
            DaemonError::ConfigValidationError(msg) => {
                write!(f, "Configuration validation error: {msg}")
            }
            DaemonError::InitializationError(msg) => {
                write!(f, "Initialization error: {msg}")
            }
            DaemonError::DaemonStopped => {
                write!(f, "The Hermes daemon has stopped.")
            }
            DaemonError::DtnError(e) => {
                write!(f, "DTN error: {e}")
            }
            DaemonError::BgpError(e) => {
                write!(f, "BGP error: {e}")
            }
        }
    }
}

impl From<DtnError> for DaemonError {
    fn from(e: DtnError) -> Self {
        DaemonError::DtnError(e)
    }
}

impl From<BgpError> for DaemonError {
    fn from(e: BgpError) -> Self {
        DaemonError::BgpError(e)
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
                write!(f, "uD3TN error: {}", e)
            }
        }
    }
}

impl From<ud3tn::Ud3tnError> for DtnError {
    fn from(e: ud3tn::Ud3tnError) -> Self {
        DtnError::Ud3tnError(e)
    }
}

#[derive(Clone, Debug)]
pub enum BgpError {
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),
    InvalidEidFormat(String),
    InvalidClaKind(String),
    InvalidClaAddress(String),
    InvalidClaFormat(String),

    BirdError(bird::BirdError),
}

impl fmt::Display for BgpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BgpError::InvalidEidFormat(eid) => write!(f, "Invalid EID format: {}", eid),
            BgpError::InvalidUriScheme(scheme) => write!(f, "Invalid URI scheme: {}", scheme),
            BgpError::InvalidEidValue(value) => write!(f, "Invalid EID value: {}", value),
            BgpError::InvalidNodeNbr(node) => write!(f, "Invalid node number: {}", node),
            BgpError::InvalidServiceNbr(service) => {
                write!(f, "Invalid service number: {}", service)
            }
            BgpError::InvalidDemuxName(name) => write!(f, "Invalid demux name: {}", name),
            BgpError::InvalidClaKind(kind) => {
                write!(f, "Invalid CLA kind: {}", kind)
            }
            BgpError::InvalidClaAddress(address) => {
                write!(f, "Invalid CLA address: {}", address)
            }
            BgpError::InvalidClaFormat(format) => {
                write!(f, "Invalid CLA format: {}", format)
            }
            BgpError::BirdError(e) => {
                write!(f, "BIRD error: {}", e)
            }
        }
    }
}

impl From<bird::BirdError> for BgpError {
    fn from(e: bird::BirdError) -> Self {
        BgpError::BirdError(e)
    }
}

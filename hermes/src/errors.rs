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
pub enum TypeError {
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),
    InvalidEidFormat(String),
    InvalidClaKind(String),
    InvalidClaAddress(String),
    InvalidClaFormat(String),
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeError::InvalidEidFormat(eid) => write!(f, "Invalid EID format: {eid}"),
            TypeError::InvalidUriScheme(scheme) => write!(f, "Invalid URI scheme: {scheme}"),
            TypeError::InvalidEidValue(value) => write!(f, "Invalid EID value: {value}"),
            TypeError::InvalidNodeNbr(node) => write!(f, "Invalid node number: {node}"),
            TypeError::InvalidServiceNbr(service) => {
                write!(f, "Invalid service number: {service}")
            }
            TypeError::InvalidDemuxName(name) => write!(f, "Invalid demux name: {name}"),
            TypeError::InvalidClaKind(kind) => {
                write!(f, "Invalid CLA kind: {kind}")
            }
            TypeError::InvalidClaAddress(address) => {
                write!(f, "Invalid CLA address: {address}")
            }
            TypeError::InvalidClaFormat(format) => {
                write!(f, "Invalid CLA format: {format}")
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum DtnError {
    Ud3tnError(ud3tn::Ud3tnError),

    TypeError(TypeError),
}

impl fmt::Display for DtnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DtnError::Ud3tnError(e) => {
                write!(f, "uD3TN error: {e}")
            }
            DtnError::TypeError(e) => {
                write!(f, "{e}")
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
    BirdError(bird::BirdError),

    TypeError(TypeError),
}

impl fmt::Display for BgpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BgpError::BirdError(e) => {
                write!(f, "BIRD error: {e}")
            }
            BgpError::TypeError(e) => {
                write!(f, "{e}")
            }
        }
    }
}

impl From<bird::BirdError> for BgpError {
    fn from(e: bird::BirdError) -> Self {
        BgpError::BirdError(e)
    }
}

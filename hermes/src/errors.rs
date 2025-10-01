use core::fmt;

use crate::bgp::adapters::bird::errors as bird;
use crate::bp::adapters::ud3tn::errors as ud3tn;

#[derive(Clone, Debug)]
pub enum DaemonError {
    ConfigFileNotFound(String),
    ConfigParsingError(String),
    ConfigValidationError(String),
    InitializationError(String),
    HermesStopped(String),
    BgpDaemonStopped(String),
    BpDaemonStopped(String),

    TypeError(TypeError),

    BpError(BpError),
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
            DaemonError::HermesStopped(msg) => {
                write!(f, "Hermes has stopped: {msg}")
            }
            DaemonError::BgpDaemonStopped(msg) => {
                write!(f, "The BGP daemon has stopped: {msg}")
            }
            DaemonError::BpDaemonStopped(msg) => {
                write!(f, "The BP daemon has stopped: {msg}")
            }
            DaemonError::BpError(e) => {
                write!(f, "DTN error: {e}")
            }
            DaemonError::BgpError(e) => {
                write!(f, "BGP error: {e}")
            }
            DaemonError::TypeError(e) => {
                write!(f, "{e}")
            }
        }
    }
}

impl From<TypeError> for DaemonError {
    fn from(e: TypeError) -> Self {
        DaemonError::TypeError(e)
    }
}

impl From<BpError> for DaemonError {
    fn from(e: BpError) -> Self {
        DaemonError::BpError(e)
    }
}

impl From<BgpError> for DaemonError {
    fn from(e: BgpError) -> Self {
        DaemonError::BgpError(e)
    }
}

#[derive(Clone, Debug)]
pub enum TypeError {
    InvalidEid(String),
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),
    InvalidCla(String),
    InvalidClaKind(String),
    InvalidClaAddress(String),
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeError::InvalidEid(eid) => write!(f, "Invalid EID: {eid}"),
            TypeError::InvalidUriScheme(scheme) => write!(f, "Invalid URI scheme: {scheme}"),
            TypeError::InvalidEidValue(value) => write!(f, "Invalid EID value: {value}"),
            TypeError::InvalidNodeNbr(node) => write!(f, "Invalid node number: {node}"),
            TypeError::InvalidServiceNbr(service) => {
                write!(f, "Invalid service number: {service}")
            }
            TypeError::InvalidDemuxName(name) => write!(f, "Invalid demux name: {name}"),
            TypeError::InvalidCla(cla) => {
                write!(f, "Invalid CLA: {cla}")
            }
            TypeError::InvalidClaKind(kind) => {
                write!(f, "Invalid CLA kind: {kind}")
            }
            TypeError::InvalidClaAddress(address) => {
                write!(f, "Invalid CLA address: {address}")
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum BpError {
    BgpWriterFatalError(String),

    Ud3tnError(ud3tn::Ud3tnError),

    TypeError(TypeError),
}

impl fmt::Display for BpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BpError::BgpWriterFatalError(fatal) => {
                write!(
                    f,
                    "The associated BGP daemon's writer has encountered a fatal error: {fatal}"
                )
            }
            BpError::Ud3tnError(e) => {
                write!(f, "uD3TN error: {e}")
            }
            BpError::TypeError(e) => {
                write!(f, "{e}")
            }
        }
    }
}

impl From<ud3tn::Ud3tnError> for BpError {
    fn from(e: ud3tn::Ud3tnError) -> Self {
        BpError::Ud3tnError(e)
    }
}

#[derive(Clone, Debug)]
pub enum BgpError {
    BpWriterFatalError(String),

    BirdError(bird::BirdError),

    TypeError(TypeError),
}

impl fmt::Display for BgpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BgpError::BpWriterFatalError(fatal) => {
                write!(
                    f,
                    "The associated BP daemon's writer has encountered a fatal error: {fatal}"
                )
            }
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

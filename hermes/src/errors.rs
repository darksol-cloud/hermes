use core::fmt;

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
        }
    }
}

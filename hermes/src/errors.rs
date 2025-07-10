use core::fmt;

#[derive(Clone, Debug)]
pub enum DtnError {
    InvalidEidFormat(String),
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),

    DtnSocketIoError(String),
    ProtoDecodeError(String),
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
            DtnError::DtnSocketIoError(err) => {
                write!(f, "DTN socket I/O error: {}", err)
            }
            DtnError::ProtoDecodeError(err) => {
                write!(f, "Protobuf decode error: {}", err)
            }
        }
    }
}

//TODO: Move this impl, and the corresponding enum variant, to its own sub error enum in the ud3tn
//adapter module.
impl From<std::io::Error> for DtnError {
    fn from(err: std::io::Error) -> Self {
        DtnError::DtnSocketIoError(err.to_string())
    }
}

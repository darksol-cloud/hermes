#[derive(Clone, Debug)]
pub enum DtnError {
    InvalidEidFormat(String),
    InvalidUriScheme(String),
    InvalidEidValue(String),
    InvalidNodeNbr(String),
    InvalidServiceNbr(String),
    InvalidDemuxName(String),
}

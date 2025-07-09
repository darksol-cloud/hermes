use crate::errors::DtnError;
use crate::types::BgpUpdateInfo;

/// BGP daemon reader. Reads routing information from a BGP daemon.
pub trait Reader {
    /// Reads routing information from the BGP daemon.
    /// Returns an error if the routing information cannot be read.
    fn read(&self) -> Result<Vec<BgpUpdateInfo>, DtnError>;
}

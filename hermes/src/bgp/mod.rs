use crate::errors::DtnError;
use crate::types::BgpUpdateMessage;

/// BGP daemon reader. Reads routing information from a BGP daemon.
pub trait reader {
    /// Reads routing information from the BGP daemon.
    /// Returns an error if the routing information cannot be read.
    fn read(&self) -> Result<Vec<BgpUpdateMessage>, DtnError>;
}

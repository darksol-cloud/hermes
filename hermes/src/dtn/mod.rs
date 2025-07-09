use crate::errors::DtnError;
use crate::types::DtnRoutingInfo;

/// DTN protocol reader. Reads routing information from a DTN daemon.
pub trait reader {
    /// Reads routing information from the DTN daemon.
    /// Returns an error if the routing information cannot be read.
    fn read(&self) -> Result<DtnRoutingInfo, DtnError>;
}

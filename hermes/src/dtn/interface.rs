use crate::{errors::DaemonError, errors::DtnError, types::DtnRoutingInfo};
use async_trait::async_trait;

#[async_trait]
pub trait DtnInterfaceReader {
    // TODO: This may not be a good name. Should be something like DTNRouteReader. See the paper
    /// Reads routing information from a DTN implementation
    /// Returns an error if the routing information cannot be read
    async fn read(&mut self) -> Result<DtnRoutingInfo, DtnError>;
}

#[async_trait]
pub trait DtnInterfaceWriter {
    /// Reads routing information from a DTN implementation
    /// Returns an error if the routing information cannot be read
    async fn write(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), DtnError>;
}

#[async_trait]
pub trait DtnDaemonReader {
    /// Initializes the reader client connection to the DTN implementation
    /// The async reader is a loop that reads DTN routing information from the DTN implementation
    async fn init_reader(&mut self) -> Result<(), DaemonError>;
}

#[async_trait]
pub trait DtnDaemonWriter {
    /// Initializes the writer client connection to the DTN implementation, to be used to send DTN routing information
    async fn init_writer(&mut self) -> Result<(), DaemonError>;

    /// Initializes the writer client connection to the DTN implementation
    /// This async writer sends DTN routing information to the DTN implementation
    async fn send(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), DaemonError>;
}

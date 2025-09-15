use crate::{errors::BpError, errors::DaemonError, types::RouteReachInfo};
use async_trait::async_trait;

#[async_trait]
pub trait BpReader {
    /// Reads routing information from a BP implementation
    /// Returns an error if the routing information cannot be read
    async fn read(&mut self) -> Result<RouteReachInfo, BpError>;
}

#[async_trait]
pub trait BpReaderDaemon {
    /// Initializes the reader client connection to the BP implementation. the async reader daemon
    /// is usually a hook or a loop that reads DTN routing information from the BP implementation
    async fn init_reader(&mut self) -> Result<(), DaemonError>;
}

#[async_trait]
pub trait BpWriter {
    /// Sends routing information to a BP implementation
    /// Returns an error if the routing information cannot be sent
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BpError>;
}

#[async_trait]
pub trait BpWriterDaemon {
    /// Initializes the writer client connection to the BP implementation. The async writer daemon
    /// is usually a hook or a loop that reads DTN routing information from the BP implementation
    async fn init_writer(&mut self) -> Result<(), DaemonError>;
}

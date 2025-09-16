use crate::{errors::BpError, errors::DaemonError, types::RouteReachInfo};
use async_trait::async_trait;

/// Interface with the BGP implementation, for adapters to implement.

#[async_trait]
pub trait BpReader {
    /// Reads routing information from a BP implementation.
    ///
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<RouteReachInfo, BpError>;
}

#[async_trait]
pub trait BpReaderDaemon {
    /// The async reader daemon is usually a hook or loop that reads route reachability information
    /// from the BP implementation using a pre-initialized reader client connection to the BP
    /// implementation.
    async fn start_reader(&mut self) -> Result<(), DaemonError>;

    /// Initializes the reader client connection to the BP implementation.
    async fn init_reader(&mut self) -> Result<(), BpError>;
}

#[async_trait]
pub trait BpWriter {
    /// Sends routing information to a BP implementation.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BpError>;
}

#[async_trait]
pub trait BpWriterDaemon {
    /// The async writer daemon is usually a hook or loop that sends route reachability information
    /// to the BP implementation using a pre-initialized writer client connection to the BP
    /// implementation.
    async fn start_writer(&mut self) -> Result<(), DaemonError>;

    /// Initializes the writer client connection to the BP implementation.
    async fn init_writer(&mut self) -> Result<(), BpError>;
}

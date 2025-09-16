use crate::{errors::BgpError, errors::DaemonError, types::RouteReachInfo};
use async_trait::async_trait;

/// Interface with the BGP implementation, for adapters to implement.

#[async_trait]
pub trait BgpReader {
    /// Reads routing information from a BGP implementation.
    ///
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<RouteReachInfo, BgpError>;
}

#[async_trait]
pub trait BgpReaderDaemon {
    /// The async reader daemon is usually a hook or loop that reads route reachability information
    /// from the BGP implementation using a pre-initialized reader client connection to the BGP
    /// implementation.
    async fn start_reader(&mut self) -> Result<(), DaemonError>;

    /// Initializes the reader client connection to the BGP implementation.
    async fn init_reader(&mut self) -> Result<(), BgpError>;
}

#[async_trait]
pub trait BgpWriter {
    /// Sends routing information to a BGP implementation.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BgpError>;
}

#[async_trait]
pub trait BgpWriterDaemon {
    /// The async writer daemon is usually a hook or loop that sends route reachability information
    /// to the BGP implementation using a pre-initialized writer client connection to the BGP
    /// implementation.
    async fn start_writer(&mut self) -> Result<(), DaemonError>;

    /// Initializes the writer client connection to the BGP implementation.
    async fn init_writer(&mut self) -> Result<(), BgpError>;
}

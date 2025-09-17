use async_trait::async_trait;

use crate::bgp::interface::BgpWriter;
use crate::errors::{BpError, DaemonError};
use crate::types::RouteReachInfo;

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
    async fn start_reader<T>(&mut self, bgp_write_hook: &mut T) -> Result<(), DaemonError>
    where
        T: BgpWriter + std::marker::Send;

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
    /// Initializes the writer client connection to the BP implementation.
    async fn init_writer(&mut self) -> Result<(), BpError>;
}

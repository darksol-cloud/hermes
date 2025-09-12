use crate::{errors::BgpError, errors::DaemonError, types::BgpUpdateInfo};
use async_trait::async_trait;

/// Interface with the BGP implementation, for adapters to implement

#[async_trait]
pub trait BgpReader {
    /// Reads routing information from a BGP implementation
    /// Returns an error if the routing information cannot be read
    async fn read(&mut self) -> Result<BgpUpdateInfo, BgpError>;
}

#[async_trait]
pub trait BgpReaderDaemon {
    /// Initializes the reader client connection to the BGP implementation
    /// The async reader is a loop that reads BGP routing information from the BGP implementation
    async fn init_reader(&mut self) -> Result<(), DaemonError>;
}

#[async_trait]
pub trait BgpWriter {
    /// Reads routing information from a DTN implementation
    /// Returns an error if the routing information cannot be read
    async fn write(&mut self, bgp_route: BgpUpdateInfo) -> Result<(), BgpError>;
    //TODO: Maybe this one should read into a dtnroutinginfo and the DTN one should read into a
    //bgpudpateinfo?
}

#[async_trait]
pub trait BgpWriterDaemon {
    /// Initializes the writer client connection to the BGP implementation, to be used to send DTN routing information
    async fn init_writer(&mut self) -> Result<(), DaemonError>;

    /// Initializes the writer client connection to the BGP implementation
    /// This async writer sends BGP UPDATE/reachabilityinfo (+route/of a route) information to the BGP implementation
    async fn send(&mut self, bgp_route: BgpUpdateInfo) -> Result<(), DaemonError>;
}

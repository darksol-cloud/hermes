use std::future::Future;

use crate::bgp::interface::BgpWriter;
use crate::errors::{BpError, DaemonError};
use crate::types::RouteReachInfo;

/// Interface with the BGP implementation, for adapters to implement.

pub trait BpReader {
    /// Reads routing information from a BP implementation.
    ///
    /// Returns an error if the routing information cannot be read.
    fn read(&mut self) -> impl Future<Output = Result<RouteReachInfo, BpError>> + Send;
}

pub trait BpReaderDaemon {
    /// The async reader daemon is usually a hook or loop that reads route reachability information
    /// from the BP implementation using a pre-initialized reader client connection to the BP
    /// implementation.
    fn start_reader<T>(
        &mut self,
        bgp_write_hook: &mut T,
    ) -> impl Future<Output = Result<(), DaemonError>> + Send
    where
        T: BgpWriter + std::marker::Send;

    /// Initializes the reader client connection to the BP implementation.
    fn init_reader(&mut self) -> impl Future<Output = Result<(), BpError>> + Send;
}

pub trait BpWriter {
    /// Sends routing information to a BP implementation.
    ///
    /// Returns an error if the routing information cannot be sent.
    fn write(&mut self, route: RouteReachInfo) -> impl Future<Output = Result<(), BpError>> + Send;
}

pub trait BpWriterDaemon {
    /// Initializes the writer client connection to the BP implementation.
    fn init_writer(&mut self) -> impl Future<Output = Result<(), BpError>> + Send;
}

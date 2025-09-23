use std::future::Future;

use crate::bp::interface::BpWriter;
use crate::errors::{BgpError, DaemonError};
use crate::types::RouteReachInfo;

/// Interface with the BGP implementation, for adapters to implement.

pub trait BgpReader {
    /// Reads routing information from a BGP implementation.
    ///
    /// Returns an error if the routing information cannot be read.
    fn read(&mut self) -> impl Future<Output = Result<RouteReachInfo, BgpError>> + Send;
}

pub trait BgpReaderDaemon {
    /// The async reader daemon is usually a hook or loop that reads route reachability information
    /// from the BGP implementation using a pre-initialized reader client connection to the BGP
    /// implementation.
    fn start_reader<T>(
        &mut self,
        bp_write_hook: &mut T,
    ) -> impl Future<Output = Result<(), DaemonError>> + Send
    where
        T: BpWriter + std::marker::Send;

    /// Initializes the reader client connection to the BGP implementation.
    fn init_reader(&mut self) -> impl Future<Output = Result<(), BgpError>> + Send;
}

pub trait BgpWriter {
    /// Sends routing information to a BGP implementation.
    ///
    /// Returns an error if the routing information cannot be sent.
    fn write(&mut self, route: RouteReachInfo)
    -> impl Future<Output = Result<(), BgpError>> + Send;
}

pub trait BgpWriterDaemon {
    /// Initializes the writer client connection to the BGP implementation.
    fn init_writer(&mut self) -> impl Future<Output = Result<(), BgpError>> + Send;
}

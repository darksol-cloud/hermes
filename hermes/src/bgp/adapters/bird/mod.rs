//! BGP adapter interface implementation for BIRD.

use std::path::PathBuf;
use tracing::{error, info, warn};

use crate::bp::interface::BpWriter;
use crate::errors::{BgpError, DaemonError};
use crate::types::RouteReachInfo;

pub mod errors;
pub mod plug;

use errors::BirdError;
//TODO: Review modules visibility

/// Configuration of a BIRD client connection to a local birdc socket and BIRD configuration file.
#[derive(Debug, Clone)]
pub struct BirdClient<'a> {
    /// TODO: add doc comments on these structs' fields
    socket_path: &'a PathBuf,
    config_path: &'a PathBuf,
    birdc_path: &'a PathBuf,
}
//TODO: should be pointers, the socket and config paths

impl<'a> BirdClient<'a> {
    /// Instanciates a new BIRD client connection configuration struct with the given socket path
    /// and config path.
    //TODO: On all the constructor functions everywhere, change config param. to be a reference
    //(&PathBuf or whatever the path equivalent is). Same for other params that should not be
    //copied, are just read, and should be only passed as reference.
    pub async fn new(
        socket_path: &'a PathBuf,
        birdc_path: &'a PathBuf,
        config_path: &'a PathBuf,
    ) -> Result<Self, BgpError> {
        Ok(BirdClient {
            socket_path,
            birdc_path,
            config_path,
        })
    }
}

// Reader implementation
use crate::bgp::interface::{BgpReader, BgpReaderDaemon};

impl<'a> BgpReader for BirdClient<'a> {
    /// Reads routing information from BIRD, using a birdc binary and a pre-initialized BirdClient
    /// client struct.
    ///
    /// Returns the corresponding route and associated reachability information.
    ///
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<RouteReachInfo, BgpError> {
        // Due to plug::read_birdc() returning a vector of RouteReachInfo, the read function cannot
        // be used, and read_birdc has to be used directly.
        // This is due to the limitations of reading routes from BIRD using birdc.
        unimplemented!();
    }
}

impl<'a> BgpReaderDaemon for BirdClient<'a> {
    /// There is no connection to initialize to start reading route reachability information from
    /// BIRD.
    async fn init_reader(&mut self) -> Result<(), BgpError> {
        if !self
            .socket_path
            .try_exists()
            .map_err(|e| BgpError::BirdError(BirdError::BirdConfError(e.to_string())))?
        {
            return Err(BgpError::BirdError(BirdError::BirdSocketError(format!(
                "Socket file does not exist"
            ))));
        } else {
            if !self
                .birdc_path
                .try_exists()
                .map_err(|e| BgpError::BirdError(BirdError::BirdConfError(e.to_string())))?
            {
                return Err(BgpError::BirdError(BirdError::BirdcError(format!(
                    "birdc binary does not exist"
                ))));
            } else {
                Ok(())
            }
        }
    }

    /// Initializes the reader client connection to BIRD. This reader daemon implementation starts
    /// a loop that reads route reachability information using a birdc binary and its socket
    /// defined in the pre-initialized BirdClient struct, then calls the corresponding BP writer
    /// hook to send the route reachability information to the BP implementation.
    async fn start_reader<T>(&mut self, bp_write_hook: &mut T) -> Result<(), DaemonError>
    where
        T: BpWriter + std::marker::Send,
    {
        //This function is dirty because it doesn't use self.read(). See self.read()
        loop {
            // Read a route from the socket
            match plug::read_birdc(self.socket_path.clone(), self.birdc_path.clone()).await {
                Ok(routes) => {
                    for route in routes {
                        info!("Retrieved route from BIRD: {:?}", route);
                        info!("Sending route to BP daemon...");
                        bp_write_hook.write(route).await; //TODO: manage errors
                    }
                }
                Err(BirdError::BirdcParsingError(e)) => {
                    error!("Error reading route: {e}");
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(DaemonError::BgpError(BgpError::BirdError(e.into())));
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5)); //TODO: make configurable
        }
    }
}

// Writer implementation
use crate::bgp::interface::{BgpWriter, BgpWriterDaemon};

impl<'a> BgpWriter for BirdClient<'a> {
    /// Sends routing information to BIRD by writing to its configuration file, using a
    /// pre-initialized BirdClient client struct, and a route reachability information struct.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BgpError> {
        if route.reachable {
            // Send the route to BIRD
            info!("Writing route to BIRD...");
            plug::birdconf_write(
                &route.eid,
                &route.cla,
                self.socket_path.clone(),
                self.birdc_path.clone(),
                self.config_path.clone(), //More bery shtuupid clone
            )
            .await?;
            info!("Route written");
        } else {
            // Delete the route from BIRD
            info!("Deleting route from BIRD...");
            plug::birdconf_remove(
                &route.eid,
                &route.cla,
                self.socket_path.clone(),
                self.birdc_path.clone(),
                self.config_path.clone(), //And another one!
            )
            .await?;
            info!("Route deleted");
        }
        Ok(())
    }
}

impl<'a> BgpWriterDaemon for BirdClient<'a> {
    /// There is no connection to initialize to start sending route reachability information to
    /// BIRD.
    async fn init_writer(&mut self) -> Result<(), BgpError> {
        if !self
            .config_path
            .try_exists()
            .map_err(|e| BgpError::BirdError(BirdError::BirdConfError(e.to_string())))?
        {
            return Err(BgpError::BirdError(BirdError::BirdConfError(format!(
                "Config file does not exist"
            ))));
        } else {
            Ok(())
        }
    }
}

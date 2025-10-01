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
pub struct BirdClient {
    /// TODO: add doc comments on these structs' fields
    socket_path: PathBuf,
    config_path: PathBuf,
    birdc_path: PathBuf,
}
//TODO: should be pointers, the socket and config paths

impl BirdClient {
    /// Instanciates a new BIRD client connection configuration struct with the given socket path
    /// and config path.
    pub async fn new(
        socket_path: PathBuf,
        birdc_path: PathBuf,
        config_path: PathBuf,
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

impl BgpReader for BirdClient {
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

impl BgpReaderDaemon for BirdClient {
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
                        bp_write_hook.write(route).await.map_err(|e| {
                            DaemonError::BgpError(BgpError::BpWriterFatalError(e.to_string()))
                        })?;
                    }
                }
                Err(BirdError::BirdcParsingError(e)) => {
                    warn!("Error reading route while parsing birdc output: {e}");
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(DaemonError::BgpError(BgpError::BirdError(e)));
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5)); //TODO: make configurable
        }
    }
}

// Writer implementation
use crate::bgp::interface::{BgpWriter, BgpWriterDaemon};

impl BgpWriter for BirdClient {
    /// Sends routing information to BIRD by writing to its configuration file, using a
    /// pre-initialized BirdClient client struct, and a route reachability information struct.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BgpError> {
        if route.reachable {
            // Send the route to BIRD
            info!("Writing route to BIRD...");
            match plug::birdconf_write(
                &route.eid,
                &route.cla,
                self.socket_path.clone(),
                self.birdc_path.clone(),
                self.config_path.clone(), //More bery shtuupid clone
            )
            .await
            {
                Ok(()) => Ok::<(), BgpError>(()),
                Err(BirdError::BirdConfDupRouteError(e)) => {
                    warn!("Error writing route to BIRD config: {e}");
                    Ok(())
                }
                Err(e) => {
                    error!("Error writing route: {e}");
                    return Err(BgpError::BirdError(e));
                }
            }?;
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

impl BgpWriterDaemon for BirdClient {
    /// There is no connection to initialize to start sending route reachability information to
    /// BIRD.
    async fn init_writer(&mut self) -> Result<(), BgpError> {
        if !self
            .config_path
            .try_exists()
            .map_err(|e| BgpError::BirdError(BirdError::BirdConfError(e.to_string())))?
        {
            Err(BgpError::BirdError(BirdError::BirdConfError(
                "Config file does not exist".to_string(),
            )))
        } else {
            Ok(())
        }
    }
}

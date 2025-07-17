use std::path::PathBuf;

use hermes::dtn::adapters::ud3tn::Ud3tn;
use hermes::dtn::adapters::ud3tn::errors::Ud3tnError;
use hermes::dtn::interface::DtnInterface;
use hermes::types::DtnRoutingInfo;

use crate::config::DtnConfigKind;
use crate::config::Ud3tnConf;
use crate::errors::DaemonError;

impl DtnInterface for Ud3tnConf {
    /// Prepares the uD3TN socket reader, and starts the loop to read DTN routing information from the AAPv2 interface
    pub(crate) async fn init_reader(socket: PathBuf, secret: String) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 reader client
        let mut ud3tn_reader = Ud3tn::new(socket, secret, true).await?;

        ud3tn_reader.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN reader: {e}"))
        })?;

        loop {
            // Read a route from the socket
            match ud3tn_reader.read().await {
                Ok(route) => {
                    dbg!(route);
                    //TODO: Send it to the configured BGP daemon
                }
                //TODO: This is an error from the lib. But, if I don't use it here, do I ever use it?
                //I'd like it wrapped in the daemonerror.
                Err(Ud3tnError::UnspecifiedLinkStatus) => {
                    println!("Encountered link with unspecified status, ignoring");
                    continue;
                }
                Err(e) => {
                    println!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    }

    /// Prepares the uD3TN socket writer
    pub(crate) async fn init_writer(socket: PathBuf, secret: String) -> Result<Ud3tn, DaemonError> {
        // Configure uD3TN AAPv2 writer client
        let mut ud3tn_writer = Ud3tn::new(socket, secret, false).await?;

        ud3tn_writer.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN writer: {e}"))
        })?;

        Ok(ud3tn_writer)
    }

    /// Sends DTN routing information through the writer client
    pub(crate) async fn send(
        ud3tn_writer: &mut Ud3tn,
        dtn_route: DtnRoutingInfo,
    ) -> Result<(), DaemonError> {
        ud3tn_writer.write(dtn_route).await?;
        Ok(())
    }
}

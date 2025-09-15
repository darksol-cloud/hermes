use std::path::PathBuf;
use std::str::FromStr;
use tracing::{debug, error, info, warn};

use crate::{
    errors::BpError,
    errors::DaemonError,
    types::{Cla, Eid, RouteReachInfo}, //TODO: try removing Cla and EID here
};

pub mod errors;
pub mod proto;
pub mod socket;

use errors::Ud3tnError;
use proto::{aap2, aap2::aap_message::Msg};

//TODO: Handle negative Ack AAPResponse (rn we assume it is always positive)

//TODO: Make sure the interfaces are used properly (like not send just
//calling write and write doing all the hard work...) - All this to make sure it's
//simpler for adapter-devs.

//TODO: Currently this code uses the socket.rs functions directly, retrieving varint length and
//stuff. Later an AAPv2 API will emerge from the socket.rs code, and this code should use that.

/// Configuration of a reader client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct Ud3tnReader {
    socket_stream: tokio::net::UnixStream,
    secret: String,
}

/// Configuration of a writer client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct Ud3tnWriter {
    socket_stream: tokio::net::UnixStream,
    secret: String,
}

use crate::bp::interface::{BpReader, BpReaderDaemon};

/// Ud3tnReader struct creation and connection initialization
impl Ud3tnReader {
    /// Instanciate a new uD3TN reader client connection configuration with the given socket path and secret
    pub async fn new(socket_path: PathBuf, secret: String) -> Result<Self, BpError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BpError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect reader client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(Ud3tnReader {
            socket_stream,
            secret,
        })
    }

    /// Initialize the reader connection to the uD3TN AAPv2 socket with the given secret
    pub(crate) async fn init(&mut self) -> Result<(), BpError> {
        init_either(&mut self.socket_stream, self.secret.clone(), true).await
    }
}

/// Reads routing information from uD3TN
/// Returns an error if the routing information cannot be read
#[async_trait::async_trait]
impl BpReader for Ud3tnReader {
    /// Read a Link message from the uD3TN AAPv2 socket and return the corresponding route and
    /// associated reachability information
    async fn read(&mut self) -> Result<RouteReachInfo, BpError> {
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let link = match msg.msg {
            Some(Msg::Link(link)) => link,
            _ => {
                //TODO: Here I should send an Ack saying I couldn't read it I suppose
                return Err(BpError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Link message, got: {:?}", msg.msg),
                )));
            }
        };
        info!("Read Link message: {:?}", link);

        // Send back AAPResponse
        let response = proto::create_aap_response(aap2::ResponseStatus::Ack);

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapResponse(response),
        )
        .await?;
        info!("Sent Ack response");

        // Build RouteReachInfo from the Link message
        let reachable: bool;

        if link.status == aap2::LinkStatus::Up.into() {
            reachable = true;
        } else if link.status == aap2::LinkStatus::Down.into()
            || link.status == aap2::LinkStatus::DropClaMapping.into()
        {
            reachable = false;
        } else if link.status == aap2::LinkStatus::Unspecified.into() {
            warn!("Link status is unspecified");
            //TODO: I think we will receive another status for such link later
            return Err(BpError::Ud3tnError(Ud3tnError::UnspecifiedLinkStatus));
        } else {
            return Err(BpError::Ud3tnError(Ud3tnError::InvalidLinkStatus(
                link.status.to_string(),
            )));
        }

        let eid = Eid::from_str(&link.peer_node_id.clone()).expect("Failed to parse EID");
        let cla = Cla::from_str(&link.peer_cla_addr.clone()).expect("Failed to parse CLA");

        Ok(RouteReachInfo {
            eid,
            cla,
            reachable,
        })
    }
}

/// Initializes the reader client connection to uD3TN. This reader daemon implementation starts a
/// loop that reads DTN routing information from uD3TN
#[async_trait::async_trait]
impl BpReaderDaemon for Ud3tnReader {
    /// Initializes the socket writer client connection to uD3TN's local AAPv2 UNIX socket and
    /// starts the loop to read DTN routing information from the AAPv2 interface
    async fn init_reader(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 reader client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN reader: {e}"))
        })?;

        loop {
            // Read a route and reach. info. from the socket
            match self.read().await {
                Ok(route) => {
                    info!("Received route from uD3TN: {:?}", route);
                    //TODO: Call the configured BGP (adapter's) hook (also rename the relevant code to adapter hooks)
                }
                //TODO: This is an error from the lib. But, if I don't use it here, do I ever use it?
                //I'd like it wrapped in the daemonerror.
                Err(BpError::Ud3tnError(Ud3tnError::UnspecifiedLinkStatus)) => {
                    info!("Encountered link with unspecified status, ignoring");
                    continue;
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    }
}

use crate::bp::interface::{BpWriter, BpWriterDaemon};

/// Ud3tnWriter struct creation and connection initialization
impl Ud3tnWriter {
    /// Instanciate a new uD3TN writer client connection configuration with the given socket path and secret
    pub async fn new(socket_path: PathBuf, secret: String) -> Result<Self, BpError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BpError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect writer client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(Ud3tnWriter {
            socket_stream,
            secret,
        })
    }

    /// Initialize the writer connection to the uD3TN AAPv2 socket with the given secret
    pub(crate) async fn init(&mut self) -> Result<(), BpError> {
        init_either(&mut self.socket_stream, self.secret.clone(), false).await
    }
}

/// Reads routing information from uD3TN
/// Returns an error if the routing information cannot be read
#[async_trait::async_trait]
impl BpWriter for Ud3tnWriter {
    /// Send a Link message to the uD3TN AAPv2 socket
    /// Sends DTN routing information through the writer client //TODO: remove this. Dupe of write
    async fn write(&mut self, rri: RouteReachInfo) -> Result<(), BpError> {
        info!("Sending uD3TN AAPv2 Link message...");
        let eid: Eid = rri.eid;
        let cla: Cla = rri.cla;

        // Constructing Link message
        // Either set to Up or Down (DropClaMapping? with Next Hop address)
        let link_status: aap2::LinkStatus = if rri.reachable {
            aap2::LinkStatus::Up
        } else {
            aap2::LinkStatus::Down
        };

        if rri.reachable {
            info!("Sending link up for eid: {}, cla: {}", eid, cla);
        } else {
            info!("Sending link down for eid: {}, cla: {}", eid, cla);
        }

        let link = proto::create_link(
            link_status,
            eid.to_string(),
            cla.to_string(),
            aap2::LinkFlags::LinkFlagDirect,
        );
        let msg = proto::create_aap_message(Msg::Link(link));

        // Sending Link message through the AAPv2 socket
        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapMessage(msg),
        )
        .await?;
        debug!("Sent link");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        debug!("Read next message's size: {}", msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        debug!("Received Ack response of status: {}", ack.response_status);

        //TODO: Handle negative responses here! Return Ok only if Ack is Ok.
        info!("uD3TN AAPv2 Link message sent");

        Ok(())
    }
}

/// Initializes the writer client connection to uD3TN. There is no dedicated async task initialized
/// here like there is for the uD3TN reader daemon, so it just initializes the connection
#[async_trait::async_trait]
impl BpWriterDaemon for Ud3tnWriter {
    /// Initializes the socket writer client connection to uD3TN's local AAPv2 UNIX socket
    async fn init_writer(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 writer client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN writer: {e}"))
        })?;

        Ok(())
    }
}

/// Initializes a reader or writer connection to the uD3TN AAPv2 socket with the given secret
pub(crate) async fn init_either(
    socket_stream: &mut tokio::net::UnixStream,
    secret: String,
    is_subscriber: bool,
) -> Result<(), BpError> {
    info!("Initializing uD3TN reader client connection");

    // Read init byte
    let initbyte = socket::read_initial_byte(socket_stream).await?;
    if initbyte != socket::INIT_BYTE {
        return Err(BpError::Ud3tnError(Ud3tnError::InvalidSocketInitByte(
            initbyte,
        )));
    }
    debug!("Read initial byte: {}", initbyte);

    // Read Welcome message
    let msg_size = socket::read_varint(socket_stream).await?;
    debug!("Read next message's size: {}", msg_size);

    let msg = socket::read_msg(socket_stream, msg_size).await?;

    let welcome = match msg.msg {
        Some(Msg::Welcome(welcome)) => welcome,
        _ => {
            return Err(BpError::Ud3tnError(Ud3tnError::InvalidMessageType(
                format!("Expected Welcome message, got: {:?}", msg.msg),
            )));
        }
    };
    debug!("Read Welcome message: {:?}", welcome);

    // Configure the client
    // TODO: If that fails, dD3TN may still have the EID bug
    //let endpoint_id: String = "dtn://hermes/reader".to_string(); (or "..writer")
    let config = proto::create_connection_config(is_subscriber, secret);
    let msg = proto::create_aap_message(Msg::Config(config));

    socket::send_msg(socket_stream, socket::SendableMessage::AapMessage(msg)).await?;
    debug!("Sent connection config");

    let msg_size = socket::read_varint(socket_stream).await?;
    debug!("Read next message's size: {}", msg_size);

    let ack = socket::read_response(socket_stream, msg_size).await?;
    debug!("Received Ack response of status: {}", ack.response_status);

    //TODO: check the ack status here (write a function for that?)

    info!("uD3TN reader client connection initialized");

    Ok(())
}

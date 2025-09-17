//! BP adapter interface implementation for uD3TN.

use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::Mutex;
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

/// Configuration of a reader and writer uD3TN client connection to a local uD3TN AAPv2 UNIX
/// socket.
#[derive(Debug, Clone)]
pub struct Ud3tnClient {
    reader_socket_stream: Arc<Mutex<tokio::net::UnixStream>>,
    reader_secret: String,
    writer_socket_stream: Arc<Mutex<tokio::net::UnixStream>>,
    /// TODO: add doc comments on these structs' fields
    writer_secret: String,
}

impl Ud3tnClient {
    /// Instanciates a new uD3TN client connection configuration with the given socket path and secret.
    pub async fn new(
        socket_path: PathBuf,
        reader_secret: String,
        writer_secret: String,
    ) -> Result<Self, BpError> {
        let reader_socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BpError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect reader client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        let writer_socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BpError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect writer client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(Ud3tnClient {
            reader_socket_stream: Arc::new(Mutex::new(reader_socket_stream)),
            reader_secret,
            writer_socket_stream: Arc::new(Mutex::new(writer_socket_stream)),
            writer_secret,
        })
    }
}

// Reader implementation
use crate::bp::interface::{BpReader, BpReaderDaemon};

#[async_trait::async_trait]
impl BpReader for Ud3tnClient {
    /// Reads routing information from uD3TN in the form of a Link message from the local AAPv2
    /// local UNIX socket using a pre-initialized Ud3tnClient client struct.
    ///
    /// Returns the corresponding route and associated reachability information.
    ///
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<RouteReachInfo, BpError> {
        let msg_size = socket::read_varint(&mut self.reader_socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let msg = socket::read_msg(&mut self.reader_socket_stream, msg_size).await?;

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
            &mut self.reader_socket_stream,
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
            //TODO: I think we will receive another status for such link later. Ask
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

#[async_trait::async_trait]
impl BpReaderDaemon for Ud3tnClient {
    /// Initializes the reader client connection to uD3TN. This reader daemon implementation starts
    /// a loop that reads route reachability information from the local AAPv2 UNIX socket defined
    /// in the pre-initialized Ud3tnClient struct, then calls the corresponding BGP writer hook to
    /// send the route reachability information to the BP implementation.

    async fn start_reader(&mut self) -> Result<(), DaemonError> {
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
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    }

    /// Initializes the reader connection to the uD3TN AAPv2 socket with the given secret.
    async fn init_reader(&mut self) -> Result<(), BpError> {
        info!("Initializing uD3TN reader client connection");
        init_either(
            &mut self.reader_socket_stream,
            self.reader_secret.clone(),
            true,
        )
        .await
    }
}

// Writer implementation
use crate::bp::interface::{BpWriter, BpWriterDaemon};

#[async_trait::async_trait]
impl BpWriter for Ud3tnClient {
    /// Sends routing information to uD3TN in the form of a Link message through the local AAPv2
    /// UNIX socket using a pre-initialized Ud3tnClient client struct, and a route reachability
    /// information struct.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, rri: RouteReachInfo) -> Result<(), BpError> {
        info!("Sending uD3TN AAPv2 Link message...");
        let eid: Eid = rri.eid;
        let cla: Cla = rri.cla;

        // Construct the Link message
        // Either set to Up or Down (DropClaMapping? with Next Hop address) TODO:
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
            aap2::LinkFlags::LinkFlagDirect, //TODO: Is this correct...? In all cases?
                                             // (reachable/non-reachable...)
        );
        let msg = proto::create_aap_message(Msg::Link(link));

        // Send Link message through the AAPv2 socket
        socket::send_msg(
            &mut self.writer_socket_stream,
            socket::SendableMessage::AapMessage(msg),
        )
        .await?;
        debug!("Sent link");

        let msg_size = socket::read_varint(&mut self.writer_socket_stream).await?;
        debug!("Read next message's size: {}", msg_size);

        let ack = socket::read_response(&mut self.writer_socket_stream, msg_size).await?;
        debug!("Received Ack response of status: {}", ack.response_status);

        //TODO: Handle negative responses here! Return Ok only if Ack is Ok.
        info!("uD3TN AAPv2 Link message sent");

        Ok(())
    }
}

#[async_trait::async_trait]
impl BpWriterDaemon for Ud3tnClient {
    /// There is no dedicated long-lived async task initialized here like there is for the uD3TN
    /// reader daemon, so there is no procedure to start. Writing route reachability information to
    /// uD3TN is simply done by calling the .write() method on Ud3tnClient.
    async fn start_writer(&mut self) -> Result<(), DaemonError> {
        Ok(())
    }

    /// Initializes the writer connection to the uD3TN AAPv2 socket with the given secret.
    async fn init_writer(&mut self) -> Result<(), BpError> {
        info!("Initializing uD3TN writer client connection");
        init_either(
            &mut self.writer_socket_stream,
            self.writer_secret.clone(),
            false,
        )
        .await
    }
}

// Helper function
/// Initializes a reader or writer connection to the uD3TN AAPv2 socket with the given secret.
pub(crate) async fn init_either(
    socket_stream: &mut Arc<Mutex<tokio::net::UnixStream>>,
    secret: String,
    is_subscriber: bool,
) -> Result<(), BpError> {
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
    let mut config = proto::create_connection_config(is_subscriber, secret);
    if is_subscriber {
        config.endpoint_id = "dtn://hermes/reader".to_string(); //TODO: These lines (and the mut)
    //is a workaround to a uD3TN bug (doc says I shouldn't have to specify an EID if I'm only
    //configuring)
    } else {
        config.endpoint_id = "dtn://hermes/writer".to_string();
    }
    let msg = proto::create_aap_message(Msg::Config(config));

    socket::send_msg(socket_stream, socket::SendableMessage::AapMessage(msg)).await?;
    debug!("Sent connection config");

    let msg_size = socket::read_varint(socket_stream).await?;
    debug!("Read next message's size: {}", msg_size);

    let ack = socket::read_response(socket_stream, msg_size).await?;
    debug!("Received Ack response of status: {}", ack.response_status);

    //TODO: check the ack status here (write a function for that?)

    info!("uD3TN client connection initialized");

    Ok(())
}

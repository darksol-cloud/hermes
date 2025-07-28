use std::path::PathBuf;
use std::str::FromStr;

pub mod errors;
pub mod proto;
pub mod socket;

use errors::Ud3tnError;
use proto::aap2;

use crate::{
    dtn::interface::{DtnDaemonReader, DtnDaemonWriter, DtnInterfaceReader, DtnInterfaceWriter},
    errors::{DaemonError, DtnError},
    types::{Cla, DtnRoutingInfo, Eid},
};

/// Configuration of a reader client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct Ud3tnReader {
    socket_path: PathBuf,
    socket_stream: tokio::net::UnixStream,
    secret: String,
}

/// Configuration of a writer client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct Ud3tnWriter {
    socket_path: PathBuf,
    socket_stream: tokio::net::UnixStream,
    secret: String,
}

//TODO: dbg!() into real debug thingy with debug levels. Maybe trace.
//TODO: Handle negative Ack AAPResponse (rn we assume it is always positive)

//TODO: Remove the unecessary &mut's

//TODO: Break this into multiple files, and make sure the interfaces are used properly (like not
//send just calling write and write doing all the hard work...) - All this to make sure it's
//simpler for adapter-devs.

impl Ud3tnReader {
    /// Instance a new uD3TN reader client connection configuration with the given socket path and secret
    pub async fn new(socket_path: PathBuf, secret: String) -> Result<Self, DtnError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                DtnError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect reader client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(Ud3tnReader {
            socket_path,
            socket_stream,
            secret,
        })
    }

    /// Initialize the reader connection to the uD3TN AAPv2 socket with the given secret
    async fn init(&mut self) -> Result<(), DtnError> {
        // Read init byte
        let initbyte = socket::read_initial_byte(&mut self.socket_stream).await?;
        if initbyte != socket::INIT_BYTE {
            return Err(DtnError::Ud3tnError(Ud3tnError::InvalidSocketInitByte(
                initbyte,
            )));
        }
        dbg!(initbyte);

        // Read Welcome message
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let welcome = match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(welcome)) => welcome,
            _ => {
                return Err(DtnError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Welcome message, got: {:?}", msg.msg),
                )));
            }
        };
        dbg!(welcome);

        // Configure the client

        let endpoint_id: String = "dtn://hermes/reader".to_string();

        let config = aap2::ConnectionConfig {
            is_subscriber: true,
            auth_type: aap2::AuthType::FibControl.into(),
            secret: self.secret.clone(),
            endpoint_id,
            ..Default::default()
        };

        let msg = aap2::AapMessage {
            msg: Some(aap2::aap_message::Msg::Config(config)),
        };

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapMessage(msg),
        )
        .await?;
        println!("Sent connection config");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        dbg!(ack);

        Ok(())
    }
}

impl Ud3tnWriter {
    /// Instance a new uD3TN writer client connection configuration with the given socket path and secret
    pub async fn new(socket_path: PathBuf, secret: String) -> Result<Self, DtnError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                DtnError::Ud3tnError(Ud3tnError::ConnectionError(format!(
                    "Failed to connect writer client to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(Ud3tnWriter {
            socket_path,
            socket_stream,
            secret,
        })
    }

    /// Initialize the writer connection to the uD3TN AAPv2 socket with the given secret
    async fn init(&mut self) -> Result<(), DtnError> {
        // Read init byte
        let initbyte = socket::read_initial_byte(&mut self.socket_stream).await?;
        if initbyte != socket::INIT_BYTE {
            return Err(DtnError::Ud3tnError(Ud3tnError::InvalidSocketInitByte(
                initbyte,
            )));
        }
        dbg!(initbyte);

        // Read Welcome message
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let welcome = match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(welcome)) => welcome,
            _ => {
                return Err(DtnError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Welcome message, got: {:?}", msg.msg),
                )));
            }
        };
        dbg!(welcome);

        // Configure the client

        let endpoint_id: String = "dtn://hermes/writer".to_string();

        let config = aap2::ConnectionConfig {
            is_subscriber: false,
            auth_type: aap2::AuthType::FibControl.into(),
            secret: self.secret.clone(),
            endpoint_id,
            ..Default::default()
        };

        let msg = aap2::AapMessage {
            msg: Some(aap2::aap_message::Msg::Config(config)),
        };

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapMessage(msg),
        )
        .await?;
        println!("Sent connection config");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        dbg!(ack);

        Ok(())
    }
}

#[async_trait::async_trait]
impl DtnInterfaceReader for Ud3tnReader {
    /// Read a Link message from the uD3TN AAPv2 socket
    async fn read(&mut self) -> Result<DtnRoutingInfo, DtnError> {
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let link = match msg.msg {
            Some(aap2::aap_message::Msg::Link(link)) => link,
            _ => {
                //TODO: Here I should send an Ack saying I couldn't read it I suppose
                return Err(DtnError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Link message, got: {:?}", msg.msg),
                )));
            }
        };
        dbg!(&link);

        // Send back AAPResponse

        let response = aap2::AapResponse {
            response_status: aap2::ResponseStatus::Ack.into(),
        };

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapResponse(response),
        )
        .await?;
        println!("Sent Ack response");

        // Build DtnRoutingInfo from the Link message

        let reachable: bool;

        if link.status == aap2::LinkStatus::Up.into() {
            reachable = true;
        } else if link.status == aap2::LinkStatus::Down.into()
            || link.status == aap2::LinkStatus::DropClaMapping.into()
        {
            reachable = false;
        } else if link.status == aap2::LinkStatus::Unspecified.into() {
            println!("Link status is unspecified");
            //TODO: I think we will receive another status for such link later
            return Err(DtnError::Ud3tnError(Ud3tnError::UnspecifiedLinkStatus));
        } else {
            return Err(DtnError::Ud3tnError(Ud3tnError::InvalidLinkStatus(
                link.status.to_string(),
            )));
        }

        let eid = Eid::from_str(&link.peer_node_id.clone()).expect("Failed to parse EID");
        let cla = Cla::from_str(&link.peer_cla_addr.clone()).expect("Failed to parse CLA");

        Ok(DtnRoutingInfo {
            eid,
            cla,
            reachable,
        })
    }
}

#[async_trait::async_trait]
impl DtnInterfaceWriter for Ud3tnWriter {
    /// Send a Link message to the uD3TN AAPv2 socket
    async fn write(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), DtnError> {
        let eid: Eid = dtn_route.eid;
        let cla: Cla = dtn_route.cla;

        // Either set to Up or Down (DropClaMapping? with Next Hop address)
        let link_status: aap2::LinkStatus = if dtn_route.reachable {
            aap2::LinkStatus::Up
        } else {
            aap2::LinkStatus::Down
        };

        if dtn_route.reachable {
            println!("Sending link up for {} ({})", eid, cla);
        } else {
            println!("Sending link down for {} ({})", eid, cla);
        }

        let link = aap2::Link {
            status: link_status.into(),
            peer_node_id: eid.to_string(),
            peer_cla_addr: cla.to_string(),
            flag: aap2::LinkFlags::LinkFlagDirect.into(), // Always set to direct
        };

        let msg = aap2::AapMessage {
            msg: Some(aap2::aap_message::Msg::Link(link)),
        };

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapMessage(msg),
        )
        .await?;
        println!("Sent link");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        dbg!(ack);

        //TODO: Handle negative responses here! Return Ok only if Ack is Ok.

        Ok(())
    }
}

#[async_trait::async_trait]
impl DtnDaemonReader for Ud3tnReader {
    /// Prepares the uD3TN socket reader, and starts the loop to read DTN routing information from
    /// the AAPv2 interface
    async fn init_reader(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 reader client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN reader: {e}"))
        })?;

        loop {
            // Read a route from the socket
            match self.read().await {
                Ok(route) => {
                    dbg!(route);
                    //TODO: Send it to the configured BGP daemon
                }
                //TODO: This is an error from the lib. But, if I don't use it here, do I ever use it?
                //I'd like it wrapped in the daemonerror.
                Err(DtnError::Ud3tnError(Ud3tnError::UnspecifiedLinkStatus)) => {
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
}

#[async_trait::async_trait]
impl DtnDaemonWriter for Ud3tnWriter {
    /// Prepares the uD3TN socket writer
    async fn init_writer(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 writer client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN writer: {e}"))
        })?;

        Ok(())
    }

    /// Sends DTN routing information through the writer client
    async fn send(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), DaemonError> {
        self.write(dtn_route).await?;
        Ok(())
    }
}

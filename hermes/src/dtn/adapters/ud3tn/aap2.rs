use std::path::PathBuf;
use std::str::FromStr;
use tracing::{info, warn};

use super::Ud3tnReader;
use super::Ud3tnWriter;
use super::errors::Ud3tnError;
use super::proto::aap2;
use super::socket;

use crate::{
    dtn::interface::{DtnInterfaceReader, DtnInterfaceWriter},
    errors::DtnError,
    types::{Cla, DtnRoutingInfo, Eid},
};

//TODO: Currently this code uses the socket.rs functions directly, retrieving varint length and
//stuff. Later an AAPv2 API will emerge from the socket.rs code, and this code should use that.

impl Ud3tnReader {
    /// Instanciate a new uD3TN reader client connection configuration with the given socket path and secret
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
            socket_stream,
            secret,
        })
    }

    /// Initialize the reader connection to the uD3TN AAPv2 socket with the given secret
    pub(crate) async fn init(&mut self) -> Result<(), DtnError> {
        // Read init byte
        let initbyte = socket::read_initial_byte(&mut self.socket_stream).await?;
        if initbyte != socket::INIT_BYTE {
            return Err(DtnError::Ud3tnError(Ud3tnError::InvalidSocketInitByte(
                initbyte,
            )));
        }
        info!("Read initial byte: {}", initbyte);

        // Read Welcome message
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let welcome = match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(welcome)) => welcome,
            _ => {
                return Err(DtnError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Welcome message, got: {:?}", msg.msg),
                )));
            }
        };
        info!("Read Welcome message: {:?}", welcome);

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
        info!("Sent connection config");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        info!("Received Ack response of status: {}", ack.response_status);

        Ok(())
    }
}

#[async_trait::async_trait]
impl DtnInterfaceReader for Ud3tnReader {
    /// Read a Link message from the uD3TN AAPv2 socket
    async fn read(&mut self) -> Result<DtnRoutingInfo, DtnError> {
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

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
        info!("Read Link message: {:?}", link);

        // Send back AAPResponse

        let response = aap2::AapResponse {
            response_status: aap2::ResponseStatus::Ack.into(),
        };

        socket::send_msg(
            &mut self.socket_stream,
            socket::SendableMessage::AapResponse(response),
        )
        .await?;
        info!("Sent Ack response");

        // Build DtnRoutingInfo from the Link message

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

impl Ud3tnWriter {
    /// Instanciate a new uD3TN writer client connection configuration with the given socket path and secret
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
            socket_stream,
            secret,
        })
    }

    /// Initialize the writer connection to the uD3TN AAPv2 socket with the given secret
    pub(crate) async fn init(&mut self) -> Result<(), DtnError> {
        // Read init byte
        let initbyte = socket::read_initial_byte(&mut self.socket_stream).await?;
        if initbyte != socket::INIT_BYTE {
            return Err(DtnError::Ud3tnError(Ud3tnError::InvalidSocketInitByte(
                initbyte,
            )));
        }
        info!("Read initial byte: {}", initbyte);

        // Read Welcome message
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let welcome = match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(welcome)) => welcome,
            _ => {
                return Err(DtnError::Ud3tnError(Ud3tnError::InvalidMessageType(
                    format!("Expected Welcome message, got: {:?}", msg.msg),
                )));
            }
        };
        info!("Read Welcome message: {:?}", welcome);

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
        info!("Sent connection config");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        info!("Received Ack response of status: {}", ack.response_status);

        Ok(())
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
            info!("Sending link up for {} ({})", eid, cla);
        } else {
            info!("Sending link down for {} ({})", eid, cla);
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
        info!("Sent link");

        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        info!("Read message size: {}", msg_size);

        let ack = socket::read_response(&mut self.socket_stream, msg_size).await?;
        info!("Received Ack response of status: {}", ack.response_status);

        //TODO: Handle negative responses here! Return Ok only if Ack is Ok.

        Ok(())
    }
}

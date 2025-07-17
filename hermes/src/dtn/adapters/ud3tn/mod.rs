use std::path::PathBuf;
use std::str::FromStr;

pub mod errors;
pub mod proto;
pub mod socket;

use errors::Ud3tnError;
use proto::aap2;

use crate::{
    dtn::interface::DtnInterface,
    types::{Cla, DtnRoutingInfo, Eid},
};

/// Configuration of a client connection to a uD3TN AAPv2 socket
pub struct Ud3tn {
    socket_path: PathBuf,
    socket_stream: tokio::net::UnixStream,
    secret: String,
    is_subscriber: bool,
}

//TODO: dbg!() into real debug thingy with debug levels. Maybe trace.
//TODO: Handle negative Ack AAPResponse (rn we assume it is always positive)

impl Ud3tn {
    /// Instance a new uD3TN client connection configuration with the given socket path and secret
    pub async fn new(
        socket_path: PathBuf,
        secret: String,
        is_subscriber: bool,
    ) -> Result<Self, Ud3tnError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                Ud3tnError::ConnectionError(format!(
                    "Failed to connect to uD3TN socket at {}: {}",
                    socket_path.display(),
                    e
                ))
            })?;

        Ok(Ud3tn {
            socket_path,
            socket_stream,
            secret,
            is_subscriber,
        })
    }

    /// Initialize the connection to the uD3TN AAPv2 socket with the given secret
    pub async fn init(&mut self) -> Result<(), errors::Ud3tnError> {
        // Read init byte
        let initbyte = socket::read_initial_byte(&mut self.socket_stream).await?;
        if initbyte != socket::INIT_BYTE {
            return Err(Ud3tnError::InvalidSocketInitByte(initbyte));
        }
        dbg!(initbyte);

        // Read Welcome message
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let welcome = match msg.msg {
            Some(aap2::aap_message::Msg::Welcome(welcome)) => welcome,
            _ => {
                return Err(Ud3tnError::InvalidMessageType(format!(
                    "Expected Welcome message, got: {:?}",
                    msg.msg
                )));
            }
        };
        dbg!(welcome);

        // Configure the client

        let endpoint_id: String = if self.is_subscriber {
            "dtn://hermes/reader".to_string()
        } else {
            "dtn://hermes/writer".to_string()
        };

        let config = aap2::ConnectionConfig {
            is_subscriber: self.is_subscriber,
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
impl DtnInterface for Ud3tn {
    type Err = errors::Ud3tnError;

    /// Read a Link message from the uD3TN AAPv2 socket
    async fn read(&mut self) -> Result<DtnRoutingInfo, Self::Err> {
        let msg_size = socket::read_varint(&mut self.socket_stream).await?;
        dbg!(msg_size);

        let msg = socket::read_msg(&mut self.socket_stream, msg_size).await?;

        let link = match msg.msg {
            Some(aap2::aap_message::Msg::Link(link)) => link,
            _ => {
                return Err(Ud3tnError::InvalidMessageType(format!(
                    "Expected Link message, got: {:?}",
                    msg.msg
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
            return Err(Ud3tnError::UnspecifiedLinkStatus);
        } else {
            return Err(Ud3tnError::InvalidLinkStatus(link.status.to_string()));
        }

        let eid = Eid::from_str(&link.peer_node_id.clone()).expect("Failed to parse EID");
        let cla = Cla::from_str(&link.peer_cla_addr.clone()).expect("Failed to parse CLA");

        Ok(DtnRoutingInfo {
            eid,
            cla,
            reachable,
        })
    }

    /// Send a Link message to the uD3TN AAPv2 socket
    async fn write(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), Self::Err> {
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

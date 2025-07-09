use tokio::{net::UnixStream, io::BufReader};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};
use prost::Message;
use std::path::Path;
use aap2::{AAPMessage, aap_message::Msg, ConnectionConfig, AuthType, Link, LinkStatus, LinkFlags};

pub async fn run(socket_path: &str) -> anyhow::Result<()> {
    let stream = UnixStream::connect(Path::new(socket_path)).await?;
    let (read_half, write_half) = stream.into_split();

    let mut reader = FramedRead::new(BufReader::new(read_half), LengthDelimitedCodec::new());
    let mut writer = FramedWrite::new(write_half, LengthDelimitedCodec::new());

    // 1. Receive Welcome
    let bytes = reader.next().await.ok_or_else(|| anyhow::anyhow!("No welcome"))??;
    let welcome_msg = AAPMessage::decode(bytes)?;
    println!("Received welcome: {:?}", welcome_msg);

    // 2. Send ConnectionConfig
    let config = ConnectionConfig {
        is_subscriber: false,
        auth_type: AuthType::AuthTypeDefault.into(),
        secret: "".to_string(),
        endpoint_id: "dtn://writer/app".to_string(),
        keepalive_seconds: 0,
    };

    let msg = AAPMessage {
        msg: Some(Msg::Config(config)),
    };

    let mut buf = Vec::new();
    msg.encode_length_delimited(&mut buf)?;
    writer.send(buf.into()).await?;

    // 3. Send Link messages (dummy data)
    let link = Link {
        status: LinkStatus::LinkStatusUp.into(),
        peer_node_id: "dtn://peer".to_string(),
        peer_cla_addr: "cla:tcp:192.168.1.1:4556".to_string(),
        flag: LinkFlags::LinkFlagDirect.into(),
    };

    let link_msg = AAPMessage {
        msg: Some(Msg::Link(link)),
    };

    let mut link_buf = Vec::new();
    link_msg.encode_length_delimited(&mut link_buf)?;
    writer.send(link_buf.into()).await?;

    println!("Link message sent.");
    Ok(())
}


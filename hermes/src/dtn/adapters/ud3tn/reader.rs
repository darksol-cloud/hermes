use tokio::{net::UnixStream, io::BufReader};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};
use prost::Message;
use std::path::Path;
use aap2::{AAPMessage, AAPResponse, aap_message::Msg, ConnectionConfig, AuthType};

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
        is_subscriber: true,
        auth_type: AuthType::AuthTypeDefault.into(),
        secret: "".to_string(),
        endpoint_id: "dtn://reader/app".to_string(),
        keepalive_seconds: 0,
    };

    let msg = AAPMessage {
        msg: Some(Msg::Config(config)),
    };

    let mut buf = Vec::new();
    msg.encode_length_delimited(&mut buf)?;
    writer.send(buf.into()).await?;

    // 3. Loop: receive Link messages
    while let Some(frame) = reader.next().await {
        let bytes = frame?;
        let msg = AAPMessage::decode(bytes)?;
        if let Some(Msg::Link(link)) = msg.msg {
            println!("Received link: {:?}", link);
        } else {
            println!("Received unexpected message: {:?}", msg);
        }
    }

    Ok(())
}


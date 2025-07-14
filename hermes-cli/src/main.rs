use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;

use hermes::errors::DtnError;
use hermes::types::Eid;

mod proto;
mod socket;

use proto::aap2;

/// A CLI to propagate EID routing information to DTN protocol implementations.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// EID of the next-hop node, with URI scheme. E.g. ipn:5.1, dtn:none, dtn://node/, dtn://node/svc
    #[arg(short, long)]
    eid: String,

    /// CLA ID and CLA-specific address to reach the next-hop bundle node. E.g. "mtcp:*,4224", "mtcp:localhost:4225" (??)
    #[arg(short, long)]
    cla: String,

    /// uD3TN AAPv2 socket path
    #[arg(short, long)]
    socket: PathBuf,

    /// uD3TN secret. Required (FIB control authentication type)
    #[arg(short = 'x', long)]
    secret: String,

    /// Increase debug verbosity
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
}

#[tokio::main]
async fn main() -> Result<(), DtnError> {
    let cli = Cli::parse();

    let eid = Eid::from_str(&cli.eid).expect("Failed to parse EID URI");
    let cla = cli.cla.clone();
    let socket = cli.socket.as_path();
    let secret = cli.secret.clone();

    println!("EID: {eid}");
    println!("CLA: {cla}");
    println!("Socket path: {}", socket.display());
    println!("Secret: {}... ;p", secret);

    // You can see how many times a particular flag or argument occurred
    // Note, only flags can have multiple occurrences
    match cli.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is INFO"),
        2 => println!("Debug mode is WARN"),
        3 => println!("Debug mode is ERROR"),
        _ => println!("Debug more is DEBUG"),
    }

    let mut stream = tokio::net::UnixStream::connect(socket).await?;

    let initbyte = socket::read_initial_byte(&mut stream).await?;

    if initbyte != socket::INIT_BYTE {
        return Err(DtnError::InvalidSocketInitByte(initbyte));
    }

    dbg!(initbyte);

    let msg_size = socket::read_varint(&mut stream).await?;

    dbg!(msg_size);

    let welcome = socket::read_welcome(&mut stream, msg_size).await?;
    dbg!(welcome);

    let config = aap2::ConnectionConfig {
        is_subscriber: false,
        auth_type: aap2::AuthType::FibControl.into(),
        secret: secret.clone(),
        endpoint_id: "dtn://hermes/test".to_string(),
        ..Default::default()
    };

    let msg = aap2::AapMessage {
        msg: Some(aap2::aap_message::Msg::Config(config)),
    };

    socket::send_msg(&mut stream, msg).await?;

    println!("Sent connection config");

    let msg_size = socket::read_varint(&mut stream).await?;

    dbg!(msg_size);

    let ack = socket::read_response(&mut stream, msg_size).await?;

    dbg!(ack);

    let link = aap2::Link {
        status: aap2::LinkStatus::Up.into(),
        peer_node_id: eid.to_string(),
        peer_cla_addr: cla.clone(),
        flag: aap2::LinkFlags::LinkFlagNone.into(), // Or is it Direct? Unclear.
    };

    let msg = aap2::AapMessage {
        msg: Some(aap2::aap_message::Msg::Link(link)),
    };

    socket::send_msg(&mut stream, msg).await?;

    println!("Sent link");

    let msg_size = socket::read_varint(&mut stream).await?;

    dbg!(msg_size);

    let ack = socket::read_response(&mut stream, msg_size).await?;

    dbg!(ack);

    //socket::connect(socket).await?;

    //let conn_conf = proto::create_connection_config(false, secret).await;
    //dbg!(conn_conf);

    Ok(())
}

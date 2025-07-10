use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;

use hermes::errors::DtnError;
use hermes::types::Eid;

mod proto;
mod socket;

/// A CLI to propagate EID routing information to DTN protocol implementations.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// EID value with URI scheme. E.g. ipn:5.1, dtn:none, dtn://node/, dtn://node/svc
    #[arg(short, long)]
    eid: String,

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
    let socket = cli.socket.as_path();
    let secret = cli.secret.clone();

    println!("EID: {eid}");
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

    socket::connect(socket).await?;

    let conn_conf = proto::create_connection_config(false, secret).await;

    dbg!(conn_conf);

    Ok(())
}

use clap::Parser;
use std::fs;
use std::path::PathBuf;

use hermes::errors::DtnError;

pub mod config;

//TODO: make this into env vars

/// A CLI to propagate EID routing information to DTN protocol implementations.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// hermesd config file path
    #[arg(short, long, default_value = "/etc/hermesd/config.toml")]
    config: PathBuf,

    /// Increase debug verbosity
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
}

#[tokio::main]
async fn main() -> Result<(), DtnError> {
    let cli = Cli::parse();

    let config = cli.config;

    println!("Config file path: {}", config.display());

    // You can see how many times a particular flag or argument occurred
    // Note, only flags can have multiple occurrences
    match cli.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is INFO"),
        2 => println!("Debug mode is WARN"),
        3 => println!("Debug mode is ERROR"),
        _ => println!("Debug more is DEBUG"),
    }

    assert!(config.exists(), "Given configuration file does not exist");

    let file = fs::read(config)
        .expect("Could not read config file")
        .iter()
        .map(|c| *c as char)
        .collect::<String>();

    println!("Config file content: {}", file);

    let my_struct: config::Config = toml::from_str(&file).expect("Config file format is invalid");

    dbg!(my_struct);

    Ok(())
}

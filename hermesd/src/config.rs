use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Config {
    bgp_daemon: String,
    dtn_daemon: String,
    bird: Option<BirdConf>,
    ud3tn: Option<Ud3tnConf>,
}

#[derive(Debug, Deserialize)]
struct BirdConf {
    socket: PathBuf,
    config: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Ud3tnConf {
    socket: PathBuf,
    secret: String,
}

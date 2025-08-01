pub mod aap2 {
    include!(concat!(env!("OUT_DIR"), "/aap2.rs"));
}
//TODO: Review modules visibility

//TODO: Actually use the functions below, to ensure correct inputs for our use of ud3tn.

//TODO: THIS COULD BE BETTER IF IT WERE impl OF THE GENERATED STRUCTS!!!!

pub fn create_aap_message(msg: Option<aap2::aap_message::Msg>) -> aap2::AapMessage {
    aap2::AapMessage { msg }
}

pub async fn create_connection_config(
    is_subscriber: bool,
    secret: String,
) -> aap2::ConnectionConfig {
    let mut config = aap2::ConnectionConfig::default(); // This sets Keepalive Seconds to 0.
    config.is_subscriber = is_subscriber;
    config.auth_type = aap2::AuthType::FibControl.into(); // We always want to use AuthType FibControl
    config.secret = secret;
    config
}

//useless? TODO: remove
pub async fn create_welcome(node_id: String) -> aap2::Welcome {
    let mut welcome = aap2::Welcome::default();
    welcome.node_id = node_id;
    welcome
}

pub async fn create_link(
    status: aap2::LinkStatus,
    peer_node_id: String,
    peer_cla_addr: String,
    flag: aap2::LinkFlags,
) -> aap2::Link {
    let mut link = aap2::Link::default();
    link.status = status.into();
    link.peer_node_id = peer_node_id;
    link.peer_cla_addr = peer_cla_addr;
    link.flag = flag.into();
    link
}

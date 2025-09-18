pub mod aap2 {
    include!(concat!(env!("OUT_DIR"), "/aap2.rs"));
}
//TODO: Review modules visibility

//TODO: THIS COULD BE BETTER IF IT WERE impl OF THE GENERATED STRUCTS!!!! ?

//TODO: Make sure only functions with io (network or file or...) are async

/// Returns an AapMessage struct
pub fn create_aap_message(msg: aap2::aap_message::Msg) -> aap2::AapMessage {
    aap2::AapMessage { msg: Some(msg) }
}

/// Returns an AapResponse struct
pub fn create_aap_response(status: aap2::ResponseStatus) -> aap2::AapResponse {
    aap2::AapResponse {
        response_status: status.into(),
        ..Default::default()
    }
}

/// Returns a Welcome struct
pub fn create_welcome(node_id: String) -> aap2::Welcome {
    aap2::Welcome { node_id }
}

/// Returns a ConnectionConfig struct tailored to Hermes's use case
pub fn create_connection_config(is_subscriber: bool, secret: String) -> aap2::ConnectionConfig {
    aap2::ConnectionConfig {
        is_subscriber,
        auth_type: aap2::AuthType::FibControl.into(),
        secret,
        ..Default::default()
    }
}

/// Returns a Link struct
pub fn create_link(
    status: aap2::LinkStatus,
    peer_node_id: String,
    peer_cla_addr: String,
    flag: aap2::LinkFlags,
) -> aap2::Link {
    aap2::Link {
        status: status.into(),
        peer_node_id,
        peer_cla_addr,
        flag: flag.into(),
    }
}

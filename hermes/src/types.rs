use crate::errors::DtnError;
use core::fmt;
use std::str::FromStr;

#[derive(Clone, Debug)]
pub struct Eid {
    scheme: UriScheme,
    value: EidValue,
}

impl FromStr for Eid {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return Err(DtnError::InvalidEidFormat(
                "EID must be in the format 'scheme:value'".to_string(),
            ));
        }

        let scheme = UriScheme::from_str(parts[0]).map_err(|e| {
            DtnError::InvalidUriScheme(format!("Invalid URI scheme: {}: {}", parts[0], e))
        })?;

        let value = EidValue::from_str(s)
            .map_err(|e| DtnError::InvalidEidValue(format!("Invalid EID value: {}: {}", s, e)))?;

        Ok(Eid { scheme, value })
    }
}

impl fmt::Display for Eid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.scheme.to_string(), self.value)
    }
}

// ///////// URI SCHEMES STUFF ///////// //

#[derive(Clone, Debug, clap::ValueEnum)]
pub enum UriScheme {
    Dtn,
    Ipn,
}

impl FromStr for UriScheme {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "dtn" => Ok(UriScheme::Dtn),
            "ipn" => Ok(UriScheme::Ipn),
            _ => Err(DtnError::InvalidUriScheme(format!(
                "Unkown URI scheme: {}",
                s
            ))),
        }
    }
}

impl fmt::Display for UriScheme {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            UriScheme::Dtn => write!(f, "dtn"),
            UriScheme::Ipn => write!(f, "ipn"),
        }
    }
}

/// dtn scheme node-name as specified in RFC 9171, section 4.2.5.1.1.
#[derive(Clone, Debug)]
pub struct NodeName(String);

/// dtn scheme demux as specified in RFC 9171, section 4.2.5.1.1.
#[derive(Clone, Debug)]
pub struct DemuxName(String);

/// ipn scheme node number as defined in RFC 9171, section 4.2.5.1.2.
#[derive(Clone, Debug)]
pub struct NodeNbr(u8);

impl NodeNbr {
    pub fn new(value: u8) -> Result<Self, DtnError> {
        if value < 10 {
            Ok(NodeNbr(value))
        } else {
            Err(DtnError::InvalidNodeNbr(format!(
                "Node number must be between 0 and 9, got: {}",
                value
            )))
        }
    }
}

/// ipn scheme service number as defined in RFC 9171, section 4.2.5.1.2.
#[derive(Clone, Debug)]
pub struct ServiceNbr(u8);

impl ServiceNbr {
    pub fn new(value: u8) -> Result<Self, DtnError> {
        if value < 10 {
            Ok(ServiceNbr(value))
        } else {
            Err(DtnError::InvalidServiceNbr(format!(
                "Service number must be between 0 and 9, got: {}",
                value
            )))
        }
    }
}

// ///////// EID VALUE STUFF ///////// //

/// Endpoint ID value
#[derive(Clone, Debug)]
pub enum EidValue {
    /// E.g. dtn:none, dtn://mynode/mydemux, dtn://mynode/
    DtnEidValue {
        node_name: Option<NodeName>,
        demux_name: Option<DemuxName>,
    },
    /// E.g. ipn:5.1
    IpnEidValue {
        node_nbr: NodeNbr,
        service_nbr: ServiceNbr,
    },
}

/// Retrieves an EID value from a string representation that starts with a URI scheme
impl FromStr for EidValue {
    type Err = DtnError;

    // TODO: This code's extensibility is less than ideal. It should be refactored to allow for
    // easy *and clean* addition of new URI schemes. TL;DR: don't hardcode the schemes validation
    // here. Maybe in their own structs, and call them here.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("dtn://") {
            let value = &s[6..];
            let parts: Vec<&str> = value.split('/').collect();
            if parts.len() != 2 {
                return Err(DtnError::InvalidEidValue(format!(
                    "Invalid DTN EID value: {}",
                    s
                )));
            }

            let node_name = if parts[0].is_empty() {
                None
            } else {
                Some(NodeName(parts[0].to_string()))
            };

            let demux_name = if parts[1].is_empty() {
                None
            } else {
                Some(DemuxName(parts[1].to_string()))
            };

            Ok(EidValue::DtnEidValue {
                node_name,
                demux_name,
            })
        } else if s.starts_with("dtn:") {
            let value = &s[4..];
            if value == "none" {
                return Ok(EidValue::DtnEidValue {
                    node_name: None,
                    demux_name: None,
                });
            } else if value.is_empty() {
                return Err(DtnError::InvalidEidValue(
                    "DTN EID value cannot be empty".to_string(),
                ));
            } else {
                return Err(DtnError::InvalidEidValue(format!(
                    "Invalid DTN EID value: {}",
                    s
                )));
            }
        } else if s.starts_with("ipn:") {
            let value = &s[4..];
            let parts: Vec<&str> = value.split('.').collect();
            if parts.len() != 2 {
                return Err(DtnError::InvalidEidValue(format!(
                    "Invalid IPN EID value: {}",
                    s
                )));
            }

            let node_nbr = NodeNbr::new(parts[0].parse().map_err(|_| {
                DtnError::InvalidEidValue(format!("Invalid node number in IPN EID: {}", parts[0]))
            })?)?;
            let service_nbr = ServiceNbr::new(parts[1].parse().map_err(|_| {
                DtnError::InvalidEidValue(format!(
                    "Invalid service number in IPN EID: {}",
                    parts[1]
                ))
            })?)?;

            Ok(EidValue::IpnEidValue {
                node_nbr,
                service_nbr,
            })
        } else {
            Err(DtnError::InvalidUriScheme(format!(
                "Unknown URI scheme in EID: {}",
                s
            )))
        }
    }
}

impl fmt::Display for EidValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EidValue::DtnEidValue {
                node_name,
                demux_name,
            } => {
                // TODO: Prettify this.
                match node_name {
                    None => {
                        write!(f, "none")
                    }
                    Some(node) => {
                        write!(f, "//{}", node.0)?;
                        match demux_name {
                            None => {
                                write!(f, "/")
                            }
                            Some(demux) => write!(f, "/{}", demux.0),
                        }
                    }
                }
            }
            EidValue::IpnEidValue {
                node_nbr,
                service_nbr,
            } => {
                write!(f, "{}.{}", node_nbr.0, service_nbr.0)
            }
        }
    }
}

// ///////// ROUTING INFORMATION STUFF ///////// //

#[derive(Clone, Debug)]
pub enum ClaKind {
    TcpClV3IpV4,
    TcpClV4,
    UdpClV1,
    UdpClV2,
    MTcpCl,
    LtpCl,
}

impl ClaKind {
    pub fn get_value(&self) -> u8 {
        match self {
            ClaKind::TcpClV3IpV4 => 0,
            ClaKind::TcpClV4 => 1,
            ClaKind::UdpClV1 => 2,
            ClaKind::UdpClV2 => 3,
            ClaKind::MTcpCl => 4,
            ClaKind::LtpCl => 5,
        }
    }
}

/// DTN Routing Information.
pub struct DtnRoutingInfo {
    pub cla: ClaKind,
    pub eid: Eid,
}

pub struct BgpUpdateInfo {
    pub flags: u8, // Path Attribute. Always of the form with 0b10XX_0000
    pub code: u8,  // Code for the attribute. Either 14 (MP_REACH_NLRI) or 15 (MP_UNREACH_NLRI)
    pub afi: u16,  // AFI for DTN is 23042
    pub dtn_routing_info: DtnRoutingInfo, // CLA and EID
}

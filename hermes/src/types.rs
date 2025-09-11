use crate::errors::DtnError;
use core::fmt;
use std::str::FromStr;

// ///////// DTN ROUTING INFORMATION STUFF ///////// //

/// DTN Routing Information. Destination node EID, next-hop CLA (kind and cla-specific address) and
/// route status (reachable, unreachable)
//TODO: Remove all the copy traits, see places where it's bad to copy, and others where it's
//necessary. (i.e, where a duplicate is truly needed. See even if those operations could be done in
//place.)
#[derive(Clone, Debug)]
pub struct DtnRoutingInfo {
    pub eid: Eid,
    pub cla: Cla,
    pub reachable: bool, // Whether the route is reachable or not
}

#[derive(Clone, Debug)]
pub struct BgpUpdateInfo {
    pub flags: u8, // Path Attribute. Always of the form with 0b10XX_0000
    pub code: u8,  // Code for the attribute. Either 14 (MP_REACH_NLRI) or 15 (MP_UNREACH_NLRI)
    // TODO: superfluous see DtnRoutingInfo struct
    pub afi: u16, // AFI for DTN is 23042
    // TODO: is useless. constant definition
    pub next_hop: String,                 // Next hop address
    pub dtn_routing_info: DtnRoutingInfo, // CLA and EID
    pub reachable: bool, // Whether the route is reachable (MP_REACH_NLRI) or not (MP_UNREACH_NLRI)
                         // TODO: superfluous see DtnRoutingInfo struct
}

// ///////// EID STUFF ///////// //

#[derive(Clone, Debug)]
pub struct Eid {
    pub scheme: UriScheme,
    pub value: EidValue,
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

/// Supported URI schemes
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

impl FromStr for NodeNbr {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let num = s
            .parse::<u8>()
            .map_err(|_| DtnError::InvalidEidValue(format!("Invalid node number: {}", s)))?;
        Ok(NodeNbr(num))
    }
}

/// ipn scheme service number as defined in RFC 9171, section 4.2.5.1.2.
#[derive(Clone, Debug)]
pub struct ServiceNbr(u8);

impl FromStr for ServiceNbr {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let num = s
            .parse::<u8>()
            .map_err(|_| DtnError::InvalidEidValue(format!("Invalid service number: {}", s)))?;
        Ok(ServiceNbr(num))
    }
}

//TODO: I really shouldn't derive Clone for everything
#[derive(Clone, Debug)]
pub struct DtnEidValue {
    /// Node name, e.g. "mynode"
    pub node_name: Option<NodeName>,
    /// Demux name, e.g. "mydemux"
    pub demux_name: Option<DemuxName>,
}

impl FromStr for DtnEidValue {
    type Err = DtnError;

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

            Ok(DtnEidValue {
                node_name,
                demux_name,
            })
        } else if s == "dtn:none" || s == "dtn:storage" {
            //TODO: "storage" may be uD3TN-specific. In which case it's not nice having it here
            return Ok(DtnEidValue {
                node_name: None,
                demux_name: None,
            });
        } else if s.is_empty() {
            return Err(DtnError::InvalidEidValue(
                "EID value cannot be empty".to_string(),
            ));
        } else {
            return Err(DtnError::InvalidUriScheme(format!(
                "Unknown URI scheme in EID: {}",
                s
            )));
        }
    }
}

impl fmt::Display for DtnEidValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.node_name {
            None => write!(f, "none"),
            Some(ref node) => {
                write!(f, "//{}", node.0)?;
                if let Some(ref demux) = self.demux_name {
                    write!(f, "/{}", demux.0)
                } else {
                    write!(f, "/")
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct IpnEidValue {
    /// Node number, e.g. 5
    pub node_nbr: NodeNbr,
    /// Service number, e.g. 1
    pub service_nbr: ServiceNbr,
}

impl FromStr for IpnEidValue {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("ipn:") {
            let value = &s[4..];
            let parts: Vec<&str> = value.split('.').collect();
            if parts.len() != 2 {
                return Err(DtnError::InvalidEidValue(format!(
                    "Invalid IPN EID value: {}",
                    s
                )));
            }

            let node_nbr = NodeNbr::from_str(parts[0]).map_err(|_| {
                DtnError::InvalidEidValue(format!("Invalid node number: {}", parts[0]))
            })?;
            let service_nbr = ServiceNbr::from_str(parts[1]).map_err(|_| {
                DtnError::InvalidEidValue(format!("Invalid service number: {}", parts[1]))
            })?;

            Ok(IpnEidValue {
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

impl fmt::Display for IpnEidValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}", self.node_nbr.0, self.service_nbr.0)
    }
}

/// Endpoint ID value
#[derive(Clone, Debug)]
pub enum EidValue {
    /// E.g. dtn:none, dtn://mynode/mydemux, dtn://mynode/
    DtnEidValue(DtnEidValue),
    /// E.g. ipn:5.1
    IpnEidValue(IpnEidValue),
}

/// Retrieves an EID value from a string representation that starts with a URI scheme
impl FromStr for EidValue {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("dtn:") {
            let value = DtnEidValue::from_str(s)?;
            Ok(EidValue::DtnEidValue(value))
        } else if s.starts_with("ipn:") {
            let value = IpnEidValue::from_str(s)?;
            Ok(EidValue::IpnEidValue(value))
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
            EidValue::DtnEidValue(value) => write!(f, "{}", value),
            EidValue::IpnEidValue(value) => write!(f, "{}", value),
        }
    }
}

// ///////// CLA STUFF ///////// //

/// Supported CLA kinds
#[derive(Clone, Debug)]
pub struct Cla {
    pub kind: ClaKind,
    pub address: ClaAddress,
}

impl FromStr for Cla {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return Err(DtnError::InvalidClaFormat(
                "CLA must be in the format 'kind:address'".to_string(),
            ));
        }

        let kind = ClaKind::from_str(parts[0])?;
        let address = ClaAddress::from_str(s)?;

        Ok(Cla { kind, address })
    }
}

impl fmt::Display for Cla {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.kind, self.address)
    }
}

#[derive(Clone, Debug)]
pub enum ClaKind {
    TcpClV3IpV4,
    TcpClV4,
    UdpClV1,
    UdpClV2,
    MTcpCl,
    LtpCl,
    Sqlite, //TODO: "storage" may be uD3TN-specific
}

impl FromStr for ClaKind {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "tcpv3" => Ok(ClaKind::TcpClV3IpV4),
            "tcpv4" => Ok(ClaKind::TcpClV4),
            "udpv1" => Ok(ClaKind::UdpClV1),
            "udpv2" => Ok(ClaKind::UdpClV2),
            "mtcp" => Ok(ClaKind::MTcpCl),
            "ltp" => Ok(ClaKind::LtpCl),
            "sqlite" => Ok(ClaKind::Sqlite),
            _ => Err(DtnError::InvalidClaKind(format!("Unknown CLA kind: {}", s))),
        }
    }
}

impl fmt::Display for ClaKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ClaKind::TcpClV3IpV4 => write!(f, "tcpv3"),
            ClaKind::TcpClV4 => write!(f, "tcpv4"),
            ClaKind::UdpClV1 => write!(f, "udpv1"),
            ClaKind::UdpClV2 => write!(f, "udpv2"),
            ClaKind::MTcpCl => write!(f, "mtcp"),
            ClaKind::LtpCl => write!(f, "ltp"),
            ClaKind::Sqlite => write!(f, "sqlite"),
        }
    }
}

/// CLA-specific address
#[derive(Clone, Debug)]
pub struct ClaAddress(pub String);

//TODO: See https://gitlab.com/d3tn/ud3tn/-/issues/253 for the parsing!!!

/// Retrieves a CLA address from a string representation
impl FromStr for ClaAddress {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(DtnError::InvalidClaAddress(
                "CLA address cannot be empty".to_string(),
            ));
        }
        Ok(ClaAddress(s.to_string()))
    }
}

impl fmt::Display for ClaAddress {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let parts: Vec<&str> = self.0.splitn(2, ':').collect();
        write!(f, "{}", parts[1])
        //TODO: Fix if there is no ':' (len is 1 but index is 1)
    }
}

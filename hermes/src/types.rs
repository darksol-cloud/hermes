//! This file defines types for routing and reachability information to be exchanged between BP and
//! BGP peers.
use crate::errors::{DtnError, TypeError::*};
use core::fmt;
use std::str::FromStr;

const DTN_AFI: u16 = 23042; // BGP AFI for DTN address family

//TODO: Remove all the copy traits, see places where it's bad to copy, and others where it's
//necessary. (i.e, where a duplicate is truly needed. See even if those operations could be done in
//place.)

/// Route reachability information of a route. Used to construct information for BGP or BP peers.
#[derive(Clone, Debug)]
pub struct RouteReachInfo {
    pub eid: Eid, // Destination node EID
    pub cla: Cla, // Next-hop CLA kind and address
    pub reachable: bool, // Whether the route is reachable or not
                  // TODO: Add EID attributes here. Could be used for holding the Destination CLA?...
}

/// DTN EID, as defined in RFC 4838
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
            return Err(DtnError::TypeError(InvalidEidFormat(
                "EID must be in the format 'scheme:value'".to_string(),
            )));
        }

        let scheme = UriScheme::from_str(parts[0])
            .map_err(|e| DtnError::TypeError(InvalidUriScheme(format!("{}: {}", parts[0], e))))?;

        let value = EidValue::from_str(s)
            .map_err(|e| DtnError::TypeError(InvalidEidValue(format!("{s}: {e}"))))?;

        Ok(Eid { scheme, value })
    }
}

impl fmt::Display for Eid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.scheme, self.value)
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
            _ => Err(DtnError::TypeError(InvalidUriScheme(format!(
                "Unkown scheme: {s}",
            )))),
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
            .map_err(|_| DtnError::TypeError(InvalidNodeNbr(s.to_string())))?;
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
            .map_err(|_| DtnError::TypeError(InvalidServiceNbr(s.to_string())))?;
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
        //TODO: Refactor this to not match on URI (then fix existing called code). Same for IPN
        //one. The logic in fromstr of EID should match on URI then call fromstr of the value.
        if s.starts_with("dtn://") {
            let value = &s[6..];
            let parts: Vec<&str> = value.split('/').collect();
            if parts.len() != 2 {
                return Err(DtnError::TypeError(InvalidEidValue(s.to_string())));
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
            //TODO: "storage" may be uD3TN-specific. In which case it's not nice having it here. Or
            //it could be defined somewhere in a standard idk. Or managed in the adapter...
            return Ok(DtnEidValue {
                node_name: None,
                demux_name: None,
            });
        } else if s.is_empty() {
            return Err(DtnError::TypeError(InvalidEidValue(
                "EID value cannot be empty".to_string(),
            )));
        } else {
            return Err(DtnError::TypeError(InvalidUriScheme(format!(
                "Unknown scheme: {s}",
            ))));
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
                return Err(DtnError::TypeError(InvalidEidValue(format!(
                    "Invalid IPN EID value: {s}"
                ))));
            }

            let node_nbr = NodeNbr::from_str(parts[0])
                .map_err(|_| DtnError::TypeError(InvalidNodeNbr(parts[0].to_string())))?;
            let service_nbr = ServiceNbr::from_str(parts[1])
                .map_err(|_| DtnError::TypeError(InvalidServiceNbr(parts[1].to_string())))?;

            Ok(IpnEidValue {
                node_nbr,
                service_nbr,
            })
        } else {
            Err(DtnError::TypeError(InvalidUriScheme(format!(
                "Unknown scheme: {s}"
            ))))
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
            Err(DtnError::TypeError(InvalidUriScheme(format!(
                "Unknown scheme: {s}"
            ))))
        }
    }
}

impl fmt::Display for EidValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EidValue::DtnEidValue(value) => write!(f, "{value}"),
            EidValue::IpnEidValue(value) => write!(f, "{value}"),
        }
    }
}

// ///////// CLA STUFF ///////// //

/// Supported CLA kinds
#[derive(Clone, Debug)]
pub struct Cla {
    pub kind: ClaKind,
    pub address: String,
}

impl FromStr for Cla {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return Err(DtnError::TypeError(InvalidClaFormat(
                "CLA must be in the format 'kind:address'".to_string(),
            )));
        }

        let kind = ClaKind::from_str(parts[0])?;
        let address = String::from_str(parts[1])
            .map_err(|_| DtnError::TypeError(InvalidClaAddress(parts[1].to_string())))?;

        //TODO: See https://gitlab.com/d3tn/ud3tn/-/issues/253 for the parsing. And parse address
        //according to CLA kind (rn it's any. This parser/types lib could be its own crate, with
        //(external...?crates) types for IPv6, etc...)
        if s.is_empty() {
            return Err(DtnError::TypeError(InvalidClaAddress(
                "CLA address cannot be empty".to_string(),
            )));
        }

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
            _ => Err(DtnError::TypeError(InvalidClaKind(format!(
                "Unknown CLA: {s}"
            )))),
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

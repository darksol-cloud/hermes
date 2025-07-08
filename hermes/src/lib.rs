use std::str::FromStr;

#[derive(Clone, Debug)]
pub enum DtnError {
    UnknownUriScheme(String),
    EmptyEidValue,
    InvalidNodeNbr(u8),
    InvalidServiceNbr(u8),
}

#[derive(Clone, Debug)]
struct Eid {
    scheme: UriScheme,
    value: EidValue,
}

impl Eid {
    pub fn new(scheme: UriScheme, value: EidValue) -> Self {
        // MAKE IT CALL THE VALIDATORS. IF NECESSARY.
        Eid { scheme, value }
    }

    pub fn get_scheme(&self) -> &UriScheme {
        &self.scheme
    }

    pub fn get_value(&self) -> &EidValue {
        &self.value
    }
}

impl FromStr for Eid {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return Err("EID must be in the format 'scheme:value'".to_string());
        }

        let scheme = match parts[0] {
            "dtn" => UriScheme::Dtn,
            "ipn" => UriScheme::Ipn,
            _ => return Err("Unknown EID scheme".to_string()),
        };

        let value = EidValue::from_str(parts[1]).map_err(|_| "Invalid EID value".to_string())?;

        Ok(Eid { scheme, value })
    }
}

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
            _ => Err(DtnError::UnknownUriScheme(s.to_string())),
        }
    }
}

#[derive(Clone, Debug)]
enum EidValue {
    DtnEidValue(String), // E.g. dtn:none, dtn://mynode/mydemux, dtn://mynode/
    IpnEidValue(String), // E.g. ipn:5.1
}

// ///////// DTN SCHEME STUFF ///////// //

struct NodeName(String);

// ///////// IPN SCHEME STUFF ///////// //

/// DTN node number. Digit between 0 and 9
struct NodeNbr(u8);

impl NodeNbr {
    pub fn new(value: u8) -> Result<Self, DtnError> {
        if value < 10 { // Lower bound unecessary: unsigned integer.
            Ok(NodeNbr(value))
        } else {
            Err(DtnError::InvalidNodeNbr(value))
        }
    }

    pub fn get_value(&self) -> u8 {
        self.0
    }
}

/// DTN service number. Digit between 0 and 9
struct ServiceNbr(u8);

impl ServiceNbr {
    pub fn new(value: u8) -> Result<Self, DtnError> {
        if value < 10 { // Lower bound unecessary: unsigned integer.
            Ok(ServiceNbr(value))
        } else {
            Err(DtnError::InvalidServiceNbr(value))
        }
    }

    pub fn get_value(&self) -> u8 {
        self.0
    }
}

struct 

impl EidValue {
    pub fn get_value(&self) -> &str {
        &self.0
    }
}

impl FromStr for EidValue {
    type Err = DtnError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err(DtnError::EmptyEidValue)
        } else {
            Ok(EidValue(s.to_string()))
        }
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

/// DTN Routing Information. This corresponds to a "Link" message in uD3TN's AAPv2, although
/// specify this in the ud3tn-specific adapter then.
pub struct DtnRoutingInfo {
    eid: Eid,
    cla: ClaKind,
}

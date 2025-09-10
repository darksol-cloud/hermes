use regex::Regex;
use std::process::Command;
use std::str::FromStr;
use tracing::info;

use crate::types::Cla;
use crate::types::ClaAddress;
use crate::types::ClaKind;
use crate::types::DtnRoutingInfo;
use crate::types::Eid;
use crate::types::EidValue;
use crate::types::UriScheme;

use super::errors::BirdError;

/// Try to read the initial AAPv2 byte from the UNIX socket stream
// TODO: This currently cannot handle multiple routes/via-s
pub(super) async fn read_birdc() -> Result<DtnRoutingInfo, BirdError> {
    let output = Command::new("sudo")
        .arg("/bin/path/birdc")
        .arg("-s")
        .arg("/tmp/bird.ctl")
        .arg("show")
        .arg("route")
        .output()
        .map_err(|e| BirdError::BirdcReadingError(format!("failed to run birdc: {e}")))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| BirdError::BirdcReadingError(format!("utf8 decode error: {e}")))?;

    // Regex for the EID line
    let eid_re = Regex::new(r"EID scheme (\d+)\s+value ([\d\.]+)").unwrap();
    // Regex for the via line
    let via_re = Regex::new(r"via ([0-9\.]+)").unwrap();

    let scheme;
    let value;
    let addr;

    if let Some(caps) = eid_re.captures(&stdout) {
        let scheme_id = caps.get(1).unwrap().as_str();
        let eid_str = caps.get(2).unwrap().as_str();

        scheme = match scheme_id {
            "0" => UriScheme::Dtn,
            "1" => UriScheme::Ipn,
            _ => {
                return Err(BirdError::BirdcParsingError(format!(
                    "unknown URI scheme {scheme_id}"
                )));
            }
        };

        value = EidValue::from_str(&format!("ipn:{eid_str}"))
            .map_err(|e| BirdError::BirdcParsingError(format!("bad EID value: {e}")))?;
    } else {
        return Err(BirdError::BirdcParsingError(
            "could not find EID line".into(),
        ));
    }

    if let Some(caps) = via_re.captures(&stdout) {
        addr = caps.get(1).unwrap().as_str().to_string();
    } else {
        return Err(BirdError::BirdcParsingError(
            "could not find via line".into(),
        ));
    }

    let eid = Eid { scheme, value };

    let cla_addr = ClaAddress::from_str(&format!("whatevs:{addr}"))
        .map_err(|e| BirdError::BirdcParsingError(format!("bad CLA address: {e}")))?;

    let cla = Cla {
        kind: ClaKind::MTcpCl,
        address: cla_addr,
    };

    dbg!(&eid, &cla, addr);

    Ok(DtnRoutingInfo {
        eid,
        cla,
        reachable: true,
    })
}

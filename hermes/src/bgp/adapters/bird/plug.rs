use regex::Regex;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::str::FromStr;
use tracing::info;

use crate::types::Cla;
use crate::types::ClaKind;
use crate::types::Eid;
use crate::types::RouteReachInfo;
use crate::types::UriScheme;
use crate::types::{DtnEidValue, EidValue, IpnEidValue};

use super::errors::BirdError;

// The adapter code that plugs to BIRD (lower level API)

//TODO: All occurences of into_os_string should not appear here. It re-types into
//an OsString (cheaply stringable)

/// Try to read the initial AAPv2 byte from the UNIX socket stream
// TODO: This currently cannot handle multiple routes/via-s
pub(super) async fn read_birdc(
    socket_path: PathBuf,
    birdc_path: PathBuf,
) -> Result<Vec<RouteReachInfo>, BirdError> {
    let output = Command::new(birdc_path.into_os_string()) // Dangerous
        .arg("-s")
        .arg(socket_path.into_os_string())
        .arg("show")
        .arg("route")
        .output()
        .map_err(|e| BirdError::BirdcError(format!("failed to run birdc: {e}")))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| BirdError::BirdcParsingError(format!("utf8 decode error: {e}")))?;

    // Regex for the EID line
    let eid_re = Regex::new(r"EID scheme (\d+)\s+value ([\d\.]+)").unwrap();
    // Regex for the via line
    let via_re = Regex::new(r"via ([0-9\.]+)").unwrap();

    let mut results = Vec::new();
    let mut lines = stdout.lines().peekable();

    while let Some(line) = lines.next() {
        if let Some(caps) = eid_re.captures(line) {
            let scheme_id = caps.get(1).unwrap().as_str();
            let eid_str = caps.get(2).unwrap().as_str();

            let scheme = match scheme_id {
                "0" => UriScheme::Ipn,
                "1" => UriScheme::Dtn,
                _ => {
                    return Err(BirdError::BirdcParsingError(format!(
                        "unknown URI scheme {scheme_id}"
                    )));
                }
            };

            let value = match scheme {
                UriScheme::Ipn => EidValue::IpnEidValue(
                    IpnEidValue::from_str(eid_str)
                        .map_err(|e| BirdError::BirdcParsingError(format!("bad EID value: {e}")))?,
                ),
                UriScheme::Dtn => EidValue::DtnEidValue(
                    DtnEidValue::from_str(eid_str)
                        .map_err(|e| BirdError::BirdcParsingError(format!("bad EID value: {e}")))?,
                ),
            };

            // The next line (or one shortly after) should have the Next Hop ("via") address
            let mut addr: Option<String> = None;
            while let Some(next_line) = lines.peek() {
                if let Some(via_caps) = via_re.captures(next_line) {
                    addr = Some(via_caps.get(1).unwrap().as_str().to_string());
                    lines.next(); // consume the via line
                    break;
                } else if eid_re.is_match(next_line) {
                    // break early if the next EID starts
                    break;
                }
                lines.next(); // skip unrelated lines
            }

            let addr = addr.ok_or_else(|| {
                BirdError::BirdcParsingError("could not find Next Hop line to parse".into())
            })?;

            let eid = Eid { scheme, value };
            let cla = Cla {
                kind: ClaKind::MTcpCl,
                address: addr,
            };

            results.push(RouteReachInfo {
                eid,
                cla,
                reachable: true,
            });
        }
    }

    if results.is_empty() {
        return Err(BirdError::BirdcParsingError(
            "no valid routes found in birdc output".into(),
        ));
    }

    Ok(results)
}

/// Add a static route into BIRD config and reload
pub(super) async fn birdconf_write(
    eid: &Eid,
    cla: &Cla,
    socket_path: PathBuf,
    birdc_path: PathBuf,
    config_path: PathBuf,
) -> Result<(), BirdError> {
    let mut config = fs::read_to_string(config_path.clone().into_os_string()) //TODO:
        //stupid clone. Should remove ALL of them - and also some copy traits.
        //TODO: Though... Maybe not Actually! all my (public only?? API?) traits should follow
        //this: https://rust-lang.github.io/api-guidelines/interoperability.html#types-eagerly-implement-common-traits-c-common-traits
        .map_err(|e| BirdError::BirdConfReadError(e.to_string()))?;

    let route_line = format!(
        " route \"{}\":\"{}\" via {};",
        eid.scheme,
        eid.value,
        cla.address.split(':').next().unwrap_or("") // Removes the port..
    );

    // Check if the route already exists
    if config.contains(&route_line) {
        return Err(BirdError::BirdConfDupRouteError(format!(
            "route is duplicate: {route_line}"
        )));
    }

    // Check if static protocol exists
    if !config.contains("protocol static {\n eid { export all; };\n") {
        // Create a static protocol block
        config.push_str("\nprotocol static {\n eid { export all; };\n");
        config.push_str(&route_line);
        config.push_str("\n}\n");
    } else {
        // Insert route inside static block if not present
        if !config.contains(&route_line) {
            let mut new_config = String::new();
            let mut entered_static = false;
            let mut entered_eid_static = false;

            for line in config.lines() {
                if !entered_eid_static && line.trim_start().starts_with("protocol static {") {
                    // Evaluate entered_eid_static to not write the route more than once
                    entered_static = true;
                } else if entered_static && line.trim_start().starts_with("eid { export all; };") {
                    entered_eid_static = true;
                } else if entered_static
                    && !entered_eid_static
                    && line.trim_start().starts_with("}")
                {
                    //Note: These starts_with("}") are totally imperfect.... This is all dirty
                    entered_static = false;
                } else if entered_static && entered_eid_static && line.trim_start().starts_with("}")
                {
                    // Write route just before closing brace
                    new_config.push_str(&route_line);
                    new_config.push('\n');
                }

                new_config.push_str(line);
                new_config.push('\n');
            }
            config = new_config;
        }
    }

    fs::write(config_path, config).map_err(|e| BirdError::BirdConfWriteError(e.to_string()))?;

    // Reload config
    birdc_reload(socket_path, birdc_path)
}

/// Remove a static route from BIRD config and reload
pub(super) async fn birdconf_remove(
    eid: &Eid,
    cla: &Cla,
    socket_path: PathBuf,
    birdc_path: PathBuf,
    config_path: PathBuf,
) -> Result<(), BirdError> {
    let config = fs::read_to_string(config_path.clone().into_os_string())
        .map_err(|e| BirdError::BirdConfReadError(e.to_string()))?;

    let route_line = format!(
        "route \"{}\":\"{}\" via {};",
        eid.scheme, eid.value, cla.address
    );

    let mut new_config = String::new();
    let mut removed = false; // Track if we removed a route

    for line in config.lines() {
        if line.trim().contains(&route_line) {
            removed = true;
            continue; // skip the route to remove
        }
        new_config.push_str(line);
        new_config.push('\n');
    }

    if !removed {
        return Err(BirdError::BirdConfMissingRouteError(route_line));
    }

    fs::write(config_path, new_config).map_err(|e| BirdError::BirdConfWriteError(e.to_string()))?;

    // Reload config
    birdc_reload(socket_path, birdc_path)
}

/// Call birdc for BIRD to re-read the config
fn birdc_reload(socket_path: PathBuf, birdc_path: PathBuf) -> Result<(), BirdError> {
    let status = Command::new(birdc_path.into_os_string()) // Dangerous
        .arg("-s")
        .arg(socket_path.into_os_string())
        .arg("configure")
        .status()
        .map_err(|e| BirdError::BirdcReconfError(e.to_string()))?;

    if !status.success() {
        return Err(BirdError::BirdcReconfError("birdc configure failed".into()));
    }
    Ok(())
}

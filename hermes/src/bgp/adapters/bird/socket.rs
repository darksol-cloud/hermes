use std::process::Command;
use std::process::Stdio;
use std::str::FromStr;
use tracing::info;

use crate::types::Cla;
use crate::types::ClaAddress;
use crate::types::DtnRoutingInfo;
use crate::types::Eid;
use crate::types::EidValue;
use crate::types::UriScheme;

use super::errors::BirdError;

/// Try to read the initial AAPv2 byte from the UNIX socket stream
pub(super) async fn read_infofoobar() -> Result<DtnRoutingInfo, BirdError> {
    let birdc_child = Command::new("sudo")
        .arg("/bin/path/birdc")
        .arg("-s")
        .arg("/tmp/bird.ctl")
        .arg("show")
        .arg("route")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let grep_child = Command::new("grep")
        .arg("EID")
        .stdin(Stdio::from(birdc_child.stdout.unwrap())) // Pipe through.
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let cut_child = Command::new("cut")
        .arg("-d")
        .arg(" ")
        .arg("-f3,5")
        .stdin(Stdio::from(grep_child.stdout.unwrap()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let output = cut_child.wait_with_output().unwrap();
    let result = str::from_utf8(&output.stdout).unwrap();
    let mut res = result.split_whitespace();

    let uri = res.next().unwrap_or("");

    let scheme = match uri {
        "0" => UriScheme::Dtn,
        "1" => UriScheme::Ipn,
        _ => panic!("unknown URI"),
    };

    let eid_s = res.next().unwrap_or("");
    let uuri = "ipn:";
    let value = EidValue::from_str(&format!("{uuri}{eid_s}")).unwrap();

    let eid = Eid { scheme, value };

    let birdc_child2 = Command::new("sudo")
        .arg("/bin/path/birdc")
        .arg("-s")
        .arg("/tmp/bird.ctl")
        .arg("show")
        .arg("route")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let grep_child2 = Command::new("grep")
        .arg("via")
        .stdin(Stdio::from(birdc_child2.stdout.unwrap())) // Pipe through.
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let cut_child2 = Command::new("cut")
        .arg("-d")
        .arg(" ")
        .arg("-f2")
        .stdin(Stdio::from(grep_child2.stdout.unwrap()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let output2 = cut_child2.wait_with_output().unwrap();
    let addr = str::from_utf8(&output2.stdout).unwrap();

    let thing = "whatevs:";
    let address = ClaAddress::from_str(&format!("{thing}{addr}")).unwrap();

    let cla = Cla {
        kind: crate::types::ClaKind::MTcpCl,
        address,
    };

    let route = DtnRoutingInfo {
        eid,
        cla,
        reachable: true,
    };

    Ok(route)
}

use sigmaos_lan_fileshare::*;
use std::path::Path;

fn main() {
    let shares = inventory(Path::new("/"));
    println!("shares: {}", shares.len());
    for s in &shares {
        println!(
            "  [{}] {} → {} ({})",
            s.kind,
            s.name,
            s.path,
            if s.read_only { "ro" } else { "rw" }
        );
        for f in &s.findings {
            println!("    ! {f}");
        }
    }
    let smb = std::fs::read_to_string("/etc/samba/smb.conf").unwrap_or_default();
    println!("smb.conf: {} bytes", smb.len());
    let testparm = std::process::Command::new("testparm").arg("-s").output();
    println!(
        "testparm: {}",
        if testparm.map(|o| o.status.success()).unwrap_or(false) {
            "ok"
        } else {
            "unavailable/failed"
        }
    );
}

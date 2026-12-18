// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! SigmaOS-LAN-fileshare — SMB/NFS share inventory and audit.
//!
//! Parses smb.conf (INI sections + includes) and /etc/exports
//! (NFS export lines). Reports shares, access flags, and
//! security findings (guest access, world-writable).

use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Share {
    pub name: String,       // section name or export path
    pub kind: &'static str, // "smb" | "nfs"
    pub path: String,
    pub comment: Option<String>,
    pub read_only: bool,
    pub guest_ok: bool,
    pub valid_users: Vec<String>,
    pub hosts_allow: Vec<String>,
    pub hosts_deny: Vec<String>,
    pub browseable: bool,
    pub options: BTreeMap<String, String>, // raw key→value
    pub findings: Vec<String>,
}

// ---------- smb.conf ----------

/// Parse smb.conf text (no include expansion — caller handles).
pub fn parse_smb(text: &str) -> Vec<Share> {
    let mut shares = Vec::new();
    let mut cur: Option<Share> = None;
    let mut globals = BTreeMap::new();

    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with(';') {
            continue;
        }
        if l.starts_with('[') && l.ends_with(']') {
            if let Some(s) = cur.take() {
                shares.push(s);
            }
            let section = l[1..l.len() - 1].trim().to_string();
            if section == "global" {
                continue;
            }
            let s = Share {
                name: section.clone(),
                kind: "smb",
                path: String::new(),
                comment: None,
                read_only: true,
                guest_ok: false,
                valid_users: vec![],
                hosts_allow: vec![],
                hosts_deny: vec![],
                browseable: true,
                options: BTreeMap::new(),
                findings: vec![],
            };
            cur = Some(s);
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let k = k.trim().to_lowercase();
        let v = v.trim();
        if cur.is_none() {
            // global section keys
            globals.insert(k, v.to_string());
            continue;
        }
        let s = cur.as_mut().unwrap();
        s.options.insert(k.clone(), v.to_string());
        match k.as_str() {
            "path" => s.path = v.to_string(),
            "comment" => s.comment = Some(v.to_string()),
            "read only" | "readonly" => s.read_only = v.eq_ignore_ascii_case("yes") || v == "true",
            "writable" | "writeable" => {
                s.read_only = !(v.eq_ignore_ascii_case("yes") || v == "true")
            }
            "guest ok" | "guestok" | "public" => {
                s.guest_ok = v.eq_ignore_ascii_case("yes") || v == "true"
            }
            "valid users" | "valid user" => {
                s.valid_users = v
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            }
            "hosts allow" => s.hosts_allow = v.split_whitespace().map(String::from).collect(),
            "hosts deny" => s.hosts_deny = v.split_whitespace().map(String::from).collect(),
            "browseable" | "browsable" => {
                s.browseable = v.eq_ignore_ascii_case("yes") || v == "true"
            }
            _ => {}
        }
    }
    if let Some(s) = cur.take() {
        shares.push(s);
    }
    // apply global defaults for guest access if "map to guest" set
    if globals.get("map to guest").is_some_and(|v| v == "Bad User") {
        for s in &mut shares {
            if s.guest_ok && s.valid_users.is_empty() {
                s.findings
                    .push("guest access without valid users restriction".into());
            }
        }
    }
    for s in &mut shares {
        if s.guest_ok {
            s.findings.push("guest access enabled".into());
        }
        if !s.read_only {
            s.findings.push("writable share".into());
        }
        if s.hosts_allow.is_empty() && s.hosts_deny.is_empty() {
            s.findings.push("no hosts allow/deny restriction".into());
        }
        if s.path.is_empty() {
            s.findings.push("no path defined".into());
        }
    }
    shares
}

// ---------- /etc/exports ----------

/// Parse one exports line: /path host1(opts) host2(opts).
pub fn parse_exports(text: &str) -> Vec<Share> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let mut it = l.split_whitespace();
        let Some(path) = it.next() else { continue };
        let mut s = Share {
            name: path.to_string(),
            kind: "nfs",
            path: path.to_string(),
            comment: None,
            read_only: true,
            guest_ok: false,
            valid_users: vec![],
            hosts_allow: vec![],
            hosts_deny: vec![],
            browseable: true,
            options: BTreeMap::new(),
            findings: vec![],
        };
        for tok in it {
            if let Some(open) = tok.find('(') {
                if tok.ends_with(')') {
                    let host = &tok[..open];
                    let opts = &tok[open + 1..tok.len() - 1];
                    s.hosts_allow.push(host.to_string());
                    for o in opts.split(',') {
                        let o = o.trim();
                        let (k, v) = o.split_once('=').unwrap_or((o, ""));
                        s.options.insert(k.to_string(), v.to_string());
                        match k {
                            "ro" => {} // ro is default; rw anywhere makes share writable
                            "rw" => s.read_only = false,
                            "no_root_squash" => s
                                .findings
                                .push("no_root_squash: root has real privileges".into()),
                            "all_squash" => {}
                            "insecure" => s
                                .findings
                                .push("insecure: allows non-reserved ports".into()),
                            "anonuid" | "anongid" => {}
                            _ => {}
                        }
                    }
                }
            } else {
                s.hosts_allow.push(tok.to_string());
            }
        }
        if s.read_only { /* fine */
        } else {
            s.findings.push("writable export".into());
        }
        if s.options.contains_key("no_root_squash") {
            // already flagged
        }
        if s.hosts_allow.iter().any(|h| h == "*" || h.contains('/')) {
            s.findings.push("broad network exposure".into());
        }
        out.push(s);
    }
    out
}

/// Load and merge smb.conf + exports from a root.
pub fn inventory(root: &Path) -> Vec<Share> {
    let mut out = Vec::new();
    let smb = root.join("etc/samba/smb.conf");
    if let Ok(t) = std::fs::read_to_string(&smb) {
        out.extend(parse_smb(&t));
    }
    let exp = root.join("etc/exports");
    if let Ok(t) = std::fs::read_to_string(&exp) {
        out.extend(parse_exports(&t));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_smb_shares() {
        let t = "[global]\nworkgroup = WORKGROUP\nmap to guest = Bad User\n\n[public]\npath = /srv/pub\nguest ok = yes\nread only = no\n\n[private]\npath = /srv/priv\nvalid users = alice, bob\nhosts allow = 192.168.1.0/24\n";
        let s = parse_smb(t);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].name, "public");
        assert!(s[0].guest_ok);
        assert!(!s[0].read_only);
        assert!(s[0].findings.iter().any(|f| f.contains("guest")));
        assert_eq!(s[1].valid_users, vec!["alice", "bob"]);
    }

    #[test]
    fn parses_exports() {
        let t = "/srv/nfs 192.168.1.0/24(rw,sync,no_root_squash) *(ro)\n/srv/ro 10.0.0.5(ro)\n";
        let e = parse_exports(t);
        assert_eq!(e.len(), 2);
        assert!(!e[0].read_only);
        assert!(e[0].findings.iter().any(|f| f.contains("no_root_squash")));
        assert!(e[0].findings.iter().any(|f| f.contains("broad")));
        assert!(e[1].read_only);
    }
}

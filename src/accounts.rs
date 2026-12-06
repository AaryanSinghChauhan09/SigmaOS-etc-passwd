//! `/etc/passwd`, `/etc/shadow`, and `/etc/group` parsing — the
//! colon-separated account databases used on Debian systems.

use std::fmt;

/// One `/etc/passwd` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswdEntry {
    pub name: String,
    pub password: String,
    pub uid: u32,
    pub gid: u32,
    pub gecos: String,
    pub home: String,
    pub shell: String,
}

/// One `/etc/shadow` line (password hash fields kept verbatim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowEntry {
    pub name: String,
    pub password: String,
    pub last_change: i64,
    pub min_days: i64,
    pub max_days: i64,
    pub warn_days: i64,
    pub inactive_days: i64,
    pub expire_date: i64,
    /// Optional flag field present in some shadow formats.
    pub flag: Option<String>,
}

/// One `/etc/group` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupEntry {
    pub name: String,
    pub password: String,
    pub gid: u32,
    pub members: Vec<String>,
}

/// One `/etc/gshadow` line: group name, hashed password, group
/// administrators, and members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GshadowEntry {
    pub name: String,
    pub password: String,
    pub administrators: Vec<String>,
    pub members: Vec<String>,
}

/// Parse failure with 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountError {
    pub line: usize,
    pub reason: String,
}

impl fmt::Display for AccountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}
impl std::error::Error for AccountError {}

fn err(line: usize, reason: impl Into<String>) -> AccountError {
    AccountError {
        line,
        reason: reason.into(),
    }
}

fn split_colon(line: &str, want: usize, lineno: usize) -> Result<Vec<&str>, AccountError> {
    let fields: Vec<&str> = line.split(':').collect();
    if fields.len() < want {
        return Err(err(
            lineno,
            format!("expected {want} fields, got {}", fields.len()),
        ));
    }
    Ok(fields)
}

fn parse_num(s: &str, lineno: usize) -> Result<u32, AccountError> {
    s.parse::<u32>()
        .map_err(|_| err(lineno, format!("invalid numeric field: {s:?}")))
}

fn parse_i64(s: &str, lineno: usize) -> Result<i64, AccountError> {
    if s.is_empty() {
        return Ok(-1); // empty aging field means "unset" (-1)
    }
    s.parse::<i64>()
        .map_err(|_| err(lineno, format!("invalid numeric field: {s:?}")))
}

/// Parse `/etc/passwd` content. Comments/blank lines are skipped.
pub fn parse_passwd(text: &str) -> Result<Vec<PasswdEntry>, AccountError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let lineno = i + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f = split_colon(line, 7, lineno)?;
        out.push(PasswdEntry {
            name: f[0].to_string(),
            password: f[1].to_string(),
            uid: parse_num(f[2], lineno)?,
            gid: parse_num(f[3], lineno)?,
            gecos: f[4].to_string(),
            home: f[5].to_string(),
            shell: f[6].to_string(),
        });
    }
    Ok(out)
}

/// Parse `/etc/shadow` content.
pub fn parse_shadow(text: &str) -> Result<Vec<ShadowEntry>, AccountError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let lineno = i + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f = split_colon(line, 8, lineno)?;
        out.push(ShadowEntry {
            name: f[0].to_string(),
            password: f[1].to_string(),
            last_change: parse_i64(f[2], lineno)?,
            min_days: parse_i64(f[3], lineno)?,
            max_days: parse_i64(f[4], lineno)?,
            warn_days: parse_i64(f[5], lineno)?,
            inactive_days: parse_i64(f[6], lineno)?,
            expire_date: parse_i64(f[7], lineno)?,
            flag: f.get(8).map(|s| s.to_string()).filter(|s| !s.is_empty()),
        });
    }
    Ok(out)
}

/// Parse `/etc/group` content.
pub fn parse_group(text: &str) -> Result<Vec<GroupEntry>, AccountError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let lineno = i + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f = split_colon(line, 4, lineno)?;
        let members = if f[3].is_empty() {
            Vec::new()
        } else {
            f[3].split(',').map(str::to_string).collect()
        };
        out.push(GroupEntry {
            name: f[0].to_string(),
            password: f[1].to_string(),
            gid: parse_num(f[2], lineno)?,
            members,
        });
    }
    Ok(out)
}

/// Parse `/etc/gshadow` content.
pub fn parse_gshadow(text: &str) -> Result<Vec<GshadowEntry>, AccountError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let lineno = i + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f = split_colon(line, 4, lineno)?;
        let list = |s: &str| {
            if s.is_empty() {
                Vec::new()
            } else {
                s.split(',').map(str::to_string).collect()
            }
        };
        out.push(GshadowEntry {
            name: f[0].to_string(),
            password: f[1].to_string(),
            administrators: list(f[2]),
            members: list(f[3]),
        });
    }
    Ok(out)
}

impl PasswdEntry {
    /// Serialize back to a passwd line.
    pub fn to_line(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{}",
            self.name, self.password, self.uid, self.gid, self.gecos, self.home, self.shell
        )
    }
}

impl ShadowEntry {
    /// Serialize back to a shadow line.
    pub fn to_line(&self) -> String {
        // -1 is the internal "unset" sentinel for empty aging fields.
        let num = |v: i64| {
            if v < 0 {
                String::new()
            } else {
                v.to_string()
            }
        };
        let base = format!(
            "{}:{}:{}:{}:{}:{}:{}:{}",
            self.name,
            self.password,
            num(self.last_change),
            num(self.min_days),
            num(self.max_days),
            num(self.warn_days),
            num(self.inactive_days),
            num(self.expire_date)
        );
        match &self.flag {
            Some(f) => format!("{base}:{f}"),
            None => base,
        }
    }

    /// Mask the password hash for display — never print secrets.
    pub fn masked_password(&self) -> String {
        match self.password.as_str() {
            "" | "!" | "*" | "x" => self.password.clone(),
            _ => "********".to_string(),
        }
    }
}

impl GroupEntry {
    /// Serialize back to a group line.
    pub fn to_line(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.name,
            self.password,
            self.gid,
            self.members.join(",")
        )
    }
}

impl GshadowEntry {
    /// Serialize back to a gshadow line.
    pub fn to_line(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.name,
            self.password,
            self.administrators.join(","),
            self.members.join(",")
        )
    }
}

/// POSIX-ish username validation (login.defs `NAME_REGEX`-like).
pub fn valid_username(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && !name.chars().next().unwrap().is_ascii_digit()
}

/// `pwck`-style consistency checks between passwd and shadow.
pub fn check_consistency(passwd: &[PasswdEntry], shadow: &[ShadowEntry]) -> Vec<String> {
    let mut problems = Vec::new();
    let shadow_names: std::collections::BTreeSet<&str> =
        shadow.iter().map(|s| s.name.as_str()).collect();
    let passwd_names: std::collections::BTreeSet<&str> =
        passwd.iter().map(|p| p.name.as_str()).collect();
    for p in passwd {
        if !shadow_names.contains(p.name.as_str()) {
            problems.push(format!("{}: no shadow entry", p.name));
        }
    }
    for s in shadow {
        if !passwd_names.contains(s.name.as_str()) {
            problems.push(format!("{}: shadow entry without passwd entry", s.name));
        }
    }
    // Duplicate detection
    let mut seen = std::collections::BTreeSet::new();
    for p in passwd {
        if !seen.insert(p.name.as_str()) {
            problems.push(format!("{}: duplicate passwd entry", p.name));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_real_passwd_shape_aaa() {
        let text =
            "root:x:0:0:root:/root:/bin/bash\ndaemon:x:1:1:daemon:/usr/sbin:/usr/sbin/nologin\n";
        let v = parse_passwd(text).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].name, "root");
        assert_eq!(v[0].uid, 0);
        assert_eq!(v[0].shell, "/bin/bash");
        assert_eq!(v[1].home, "/usr/sbin");
    }

    #[test]
    fn parse_shadow_with_aging_and_flag_aaa() {
        let text = "root:$6$abc:19000:0:99999:7:::\nuser:*:19001::::::\n";
        let v = parse_shadow(text).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].password, "$6$abc");
        assert_eq!(v[0].max_days, 99999);
        assert_eq!(v[1].password, "*");
    }

    #[test]
    fn parse_group_members_aaa() {
        let v = parse_group("sudo:x:27:alice,bob\nogroup:x:1000:\n").unwrap();
        assert_eq!(v[0].members, vec!["alice", "bob"]);
        assert!(v[1].members.is_empty());
    }

    #[test]
    fn roundtrip_lines_aaa() {
        let text = "root:x:0:0:root:/root:/bin/bash\n";
        let v = parse_passwd(text).unwrap();
        assert_eq!(v[0].to_line(), "root:x:0:0:root:/root:/bin/bash");
        let s = parse_shadow("root:$6$x:1:2:3:4:5:6:flag\n").unwrap();
        assert_eq!(s[0].to_line(), "root:$6$x:1:2:3:4:5:6:flag");
        let g = parse_group("sudo:x:27:a,b\n").unwrap();
        assert_eq!(g[0].to_line(), "sudo:x:27:a,b");
    }

    #[test]
    fn malformed_line_reports_number_aaa() {
        let err = parse_passwd("ok:x:1:1::/h:/s\nbad:line\n").unwrap_err();
        assert_eq!(err.line, 2);
    }

    #[test]
    fn consistency_finds_orphans_aaa() {
        let p = parse_passwd("alice:x:1000:1000::/home/a:/bin/sh\n").unwrap();
        let s = parse_shadow("bob:$6$x:1::::::\n").unwrap();
        let problems = check_consistency(&p, &s);
        assert!(problems.iter().any(|m| m.contains("alice")));
        assert!(problems.iter().any(|m| m.contains("bob")));
    }

    #[test]
    fn masked_password_hides_hash_aaa() {
        let s = parse_shadow("u:$6$secret:1::::::\n").unwrap();
        assert_eq!(s[0].masked_password(), "********");
        let s2 = parse_shadow("u:!:1::::::\n").unwrap();
        assert_eq!(s2[0].masked_password(), "!");
    }

    #[test]
    fn parse_gshadow_roundtrip_aaa() {
        let v = parse_gshadow("sudo:!::alice,bob\n").unwrap();
        assert_eq!(v[0].name, "sudo");
        assert!(v[0].administrators.is_empty());
        assert_eq!(v[0].members, vec!["alice", "bob"]);
        assert_eq!(v[0].to_line(), "sudo:!::alice,bob");
    }

    #[test]
    fn username_validation_aaa() {
        assert!(valid_username("alice_01"));
        assert!(!valid_username("1alice"));
        assert!(!valid_username(""));
        assert!(!valid_username("has space"));
    }
}

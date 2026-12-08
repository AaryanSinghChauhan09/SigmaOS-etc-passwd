#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-etc-passwd: /etc/passwd, /etc/shadow, /etc/group account
//! database parsing and validation (Debian account conventions).

/// Parsers and consistency checks for the account databases.
pub mod accounts;

pub use accounts::{
    check_consistency, parse_group, parse_gshadow, parse_passwd, parse_shadow, valid_username,
    AccountError, GroupEntry, GshadowEntry, PasswdEntry, ShadowEntry,
};

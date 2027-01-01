//! # LibraryMountain::IPC::ReactorCoverage::Shape::Known: known Common IPC channel lookup
//!
//! ## Contract
//!
//! - `Fn(command)` MUST return `Some(Common::IPC::Channel::Enum)` when the
//!   Common channel registry parses `command` as a known wire, and `None`
//!   otherwise.
//!
//! ## Limits
//!
//! - Read-only wrapper over `Common::IPC::Channel::Enum::from_str`; the
//!   registry stays the single source of truth.

use std::str::FromStr;

use Common::IPC::Channel::Enum as Channel;

/// Return the Common channel for a known wire, or `None`.
pub fn Fn(command: &str) -> Option<Channel> { Channel::from_str(command).ok() }

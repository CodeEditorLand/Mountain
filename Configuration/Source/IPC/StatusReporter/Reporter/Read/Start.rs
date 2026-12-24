//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Start: start instant
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> SystemTime`: returns the reporter's `start_time` instant
//!   that every uptime in this family is measured from.
//!
//! ## Limits
//!
//! - Returns a copy of the stored instant; it does not read a clock or verify
//!   that the instant is in the past.

/// Returns the reporter's process-relative start instant.
pub(crate) fn Fn(Reporter:&Struct) -> SystemTime { Reporter.start_time }

use std::time::SystemTime;

use crate::IPC::StatusReporter::Reporter::Struct;

//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Start: start instant
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> u64`: returns the reporter's `start_time` wall-clock
//!   milliseconds that every uptime in this family is measured from.
//!
//! ## Limits
//!
//! - Returns a copy of the stored instant; it does not read a clock or verify
//!   that the instant is in the past.

/// Returns the reporter's start instant in epoch milliseconds.
pub(crate) fn Fn(Reporter: &StatusReporterReporter) -> u64 {
	Reporter.start_time
}

use crate::IPC::StatusReporter::Reporter::StatusReporterReporter;

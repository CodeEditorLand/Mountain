//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Record::Error: count failure
//!
//! ## Contract
//!
//! - `Fn(&Struct)`: increments `error_count` by one with an atomic fetch-add.
//! - `MUST NOT` fail or panic: the atomic fetch-add has no lock to poison.
//!
//! ## Limits
//!
//! - Returns nothing; an overflow wraps silently.
//! - The `u32` increment is unchecked; nothing reports or clamps overflow.

/// Increments the shared failed-operation counter by one.
pub(crate) fn Fn(Reporter: &StatusReporterReporter) {
	Reporter.error_count.fetch_add(1, Ordering::AcqRel);
}

use std::sync::atomic::Ordering;

use crate::IPC::StatusReporter::Reporter::StatusReporterReporter;

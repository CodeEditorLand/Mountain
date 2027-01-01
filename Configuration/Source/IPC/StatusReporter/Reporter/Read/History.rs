//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::History: report ring
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<Vec<IPCStatusReport>, String>`: returns a copy of
//!   the `status_history` ring, oldest first.
//! - Refuses a poisoned `status_history` lock (mechanism: `map_err` returns
//!   `Err`).
//!
//! ## Limits
//!
//! - The caller receives a clone, not a live handle; ring size and ordering are
//!   owned by `Reporter::Generate::Report`.

/// Returns a copy of the last-100 status report ring, oldest first.
///
/// # Errors
/// Returns a string error when the status-history lock is poisoned.
pub(crate) fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<Vec<IPCStatusReport>, String> {
	let History = Reporter.status_history.lock().map_err(|Error| {
		format!("Failed to access status history: {}", Error)
	})?;

	Ok(History.clone())
}

use crate::IPC::StatusReporter::{
	Report::IPCStatusReport::ReportIPCStatusReport as IPCStatusReport,
	Reporter::StatusReporterReporter,
};

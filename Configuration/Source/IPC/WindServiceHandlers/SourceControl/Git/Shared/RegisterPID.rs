//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::RegisterPID: record a spawned PID
//!
//! ## Contract
//!
//! - `Fn(OperationID: &str, PID: u32)`: inserts `<PID>` under `<OperationID>`
//!   in the global registry.
//! - Refuses an empty `OperationID` by returning without inserting (mechanism:
//!   early `if` return).
//!
//! ## Limits
//!
//! - An existing entry for the same id is overwritten without terminating the
//!   previous PID; the insert result is ignored.

/// Registers `<PID>` under `<OperationID>`.
pub fn Fn(OperationID: &str, PID: u32) {
	if OperationID.is_empty() {
		return;
	}

	let _ = super::RunningProcesses().insert(OperationID.to_string(), PID);
}

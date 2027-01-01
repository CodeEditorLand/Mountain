//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::ClearPID: remove a finished PID
//!
//! ## Contract
//!
//! - `Fn(OperationID: &str)`: removes the entry for `<OperationID>` from the
//!   global registry.
//! - Refuses an empty `OperationID` by returning without touching the registry
//!   (mechanism: early `if` return).
//!
//! ## Limits
//!
//! - Removing a missing key is a no-op, and the stored PID is not checked for
//!   liveness or ownership.

/// Removes the registry entry for `<OperationID>`.
pub fn Fn(OperationID: &str) {
	if OperationID.is_empty() {
		return;
	}

	super::RunningProcesses().remove(OperationID);
}

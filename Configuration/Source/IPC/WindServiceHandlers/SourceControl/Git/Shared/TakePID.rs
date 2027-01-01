//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::TakePID: consume a PID for cancel
//!
//! ## Contract
//!
//! - `Fn(OperationID: &str) -> Option<u32>`: removes and returns the PID
//!   registered for `<OperationID>`.
//! - Refuses an empty `OperationID` by returning `None` without touching the
//!   registry, and a missing id returns `None` (mechanism: early `if` return
//!   and `Option`).
//!
//! ## Limits
//!
//! - The entry is consumed even if the caller fails to terminate the PID;
//!   liveness is not checked and a second call returns `None`.

/// Removes and returns the PID registered for `<OperationID>`.
pub fn Fn(OperationID: &str) -> Option<u32> {
	if OperationID.is_empty() {
		return None;
	}

	super::RunningProcesses().remove(OperationID)
}

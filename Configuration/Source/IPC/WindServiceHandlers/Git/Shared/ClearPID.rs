//! # Mountain::IPC::WindServiceHandlers::Git::Shared::ClearPID
//!
//! ## What this is
//!
//! Removes a completed PID from the global registry by `OperationID`.
//!
//! ## What it refuses
//!
//! - An empty `OperationID`: ignored rather than touching the registry.

pub fn Fn(OperationID:&str) {
	if OperationID.is_empty() {
		return;
	}

	super::running_processes().remove(OperationID);
}

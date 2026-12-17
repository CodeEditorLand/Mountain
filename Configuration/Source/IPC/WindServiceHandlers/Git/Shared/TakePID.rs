//! # Mountain::IPC::WindServiceHandlers::Git::Shared::TakePID
//!
//! ## What this is
//!
//! Atomically removes and returns a PID for cancel operations.
//!
//! ## What it refuses
//!
//! - An empty `OperationID`: returns `None` without touching the registry.

pub fn Fn(OperationID:&str) -> Option<u32> {
	if OperationID.is_empty() {
		return None;
	}

	super::running_processes().remove(OperationID)
}

//! # Mountain::IPC::WindServiceHandlers::Git::Shared::RegisterPID
//!
//! ## What this is
//!
//! Registers a spawned PID under its `OperationID` in the global registry.
//!
//! ## What it refuses
//!
//! - An empty `OperationID`: ignored rather than inserting an unkeyed entry.

pub fn Fn(OperationID:&str, PID:u32) {
	if OperationID.is_empty() {
		return;
	}

	let _ = super::running_processes().insert(OperationID.to_string(), PID);
}

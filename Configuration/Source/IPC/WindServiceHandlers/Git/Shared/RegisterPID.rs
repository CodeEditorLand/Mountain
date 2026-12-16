//! Registers a spawned PID under its OperationID.

pub fn Fn(OperationID:&str, PID:u32) {
	if OperationID.is_empty() {
		return;
	}

	let _ = super::running_processes().insert(OperationID.to_string(), PID);
}

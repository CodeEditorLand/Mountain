//! Registers a spawned PID under its OperationID.

pub fn Fn(OperationID:&str, Pid:u32) {
	if OperationID.is_empty() {
		return;
	}

	if let Ok(mut Map) = super::running_processes().lock() {
		Map.insert(OperationID.to_string(), Pid);
	}
}

//! Registers a spawned PID under its OperationID.

pub fn Fn(OperationID:&str, PID:u32) {
	if OperationID.is_empty() {
		return;
	}

	match super::running_processes().lock() {
		Ok(mut Map) => {
			Map.insert(OperationID.to_string(), PID);
		},

		Err(_) => {},
	}
}

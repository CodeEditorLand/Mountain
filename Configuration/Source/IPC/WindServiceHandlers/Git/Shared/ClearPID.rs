//! Removes a completed PID from the registry.

pub fn Fn(OperationID:&str) {
	if OperationID.is_empty() {
		return;
	}

	match super::running_processes().lock() {
		Ok(mut Map) => {
			Map.remove(OperationID);
		},

		Err(_) => {},
	}
}

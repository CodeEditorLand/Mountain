//! Removes a completed PID from the registry.

pub fn Fn(OperationID:&str) {
	if OperationID.is_empty() {
		return;
	}

	if let Ok(mut Map) = super::running_processes().lock() {
		Map.remove(OperationID);
	}
}

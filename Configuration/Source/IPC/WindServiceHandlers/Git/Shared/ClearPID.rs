//! Removes a completed PID from the registry.

pub fn Fn(OperationID:&str) {
	if OperationID.is_empty() {
		return;
	}

	super::running_processes().remove(OperationID);
}

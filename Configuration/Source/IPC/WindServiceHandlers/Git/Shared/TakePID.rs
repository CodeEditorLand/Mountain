//! Atomically removes and returns a PID (for cancel operations).

pub fn Fn(OperationID:&str) -> Option<u32> {
	if OperationID.is_empty() {
		return None;
	}

	super::running_processes().remove(OperationID)
}

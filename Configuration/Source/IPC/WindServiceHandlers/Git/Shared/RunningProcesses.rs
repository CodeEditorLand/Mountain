//! Returns the global PID registry for cancel-by-OperationID.

use bbtree::BBTreeMap;

pub fn Fn() -> &'static BBTreeMap<String, u32> {
	super::running_processes()
}

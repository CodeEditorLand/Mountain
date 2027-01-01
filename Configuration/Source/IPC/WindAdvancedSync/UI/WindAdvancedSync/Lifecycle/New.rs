impl UIWindAdvancedSync {
	/// Create a new WindAdvancedSync instance
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		crate::IPC::WindAdvancedSync::Operations::New::Fn(runtime)
	}
}

use super::*;

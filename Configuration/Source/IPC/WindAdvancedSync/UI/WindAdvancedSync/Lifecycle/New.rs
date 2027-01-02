//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::New: create a new WindAdvancedSync instance

impl UIWindAdvancedSync {
	/// Create a new WindAdvancedSync instance
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		crate::IPC::WindAdvancedSync::Operations::New::Fn(runtime)
	}
}

use super::*;

//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter::New: creates the factory over `runtime`

impl WindServiceAdaptersWindServiceAdapter {
	/// Creates the factory over `runtime`.
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		dev_log!("ipc", "[WindServiceAdapters] Creating Wind service adapter");

		Self { runtime }
	}
}

use super::*;

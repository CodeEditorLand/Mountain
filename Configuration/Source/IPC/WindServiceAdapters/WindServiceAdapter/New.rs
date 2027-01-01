impl WindServiceAdaptersWindServiceAdapter {
	/// Creates the factory over `runtime`.
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		dev_log!("ipc", "[WindServiceAdapters] Creating Wind service adapter");

		Self { runtime }
	}
}

use super::*;

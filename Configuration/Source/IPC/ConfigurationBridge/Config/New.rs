//! # LibraryMountain::IPC::ConfigurationBridge::Config::New: create a new configuration bridge

impl IPCConfigurationBridge {
	/// Create a new configuration bridge
	pub fn new(runtime: Arc<ApplicationRunTime>) -> Self {
		dev_log!(
			"config",
			"[ConfigurationBridge] Creating configuration bridge"
		);

		Self { runtime }
	}
}

use super::*;

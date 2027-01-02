//! # LibraryMountain::IPC::ConfigurationBridge::Config::GetWindDesktopConfiguration: get Wind-compatible desktop configuration

impl IPCConfigurationBridge {
	/// Get Wind-compatible desktop configuration
	///
	/// # Errors
	/// Returns a string error when reading Mountain's configuration or
	/// converting it to the Wind shape fails.
	pub async fn GetWindDesktopConfiguration(
		&self,
	) -> Result<WindDesktopConfiguration, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Getting Wind desktop configuration"
		);

		// Get the current Mountain configuration
		let mountain_config = self.GetMountainConfiguration().await?;

		// Convert to Wind format using the service adapter
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		dev_log!("config", "[ConfigurationBridge] Wind configuration ready");

		Ok(service_adapter.ConvertToWindConfiguration(mountain_config).await?)
	}
}

use super::*;

//! # LibraryMountain::IPC::ConfigurationBridge::Sync::SynchronizeConfiguration: synchronize configuration between Mountain and Wind

impl IPCConfigurationBridge {
	/// Synchronize configuration between Mountain and Wind
	///
	/// # Errors
	/// Returns a string error when reading, converting or sending the
	/// configuration fails.
	pub async fn SynchronizeConfiguration(&self) -> Result<(), String> {
		dev_log!("config", "[ConfigurationBridge] Synchronizing configuration");

		// Get Mountain's current configuration
		let mountain_config = self.GetMountainConfiguration().await?;

		// Convert to Wind format
		let service_adapter = WindServiceAdapter::new(self.runtime.clone());

		// Send configuration to Wind via IPC
		self.SendConfigurationToWind(
			service_adapter.ConvertToWindConfiguration(mountain_config).await?,
		)
		.await?;

		dev_log!("config", "[ConfigurationBridge] Configuration synchronized");

		Ok(())
	}
}

use super::*;

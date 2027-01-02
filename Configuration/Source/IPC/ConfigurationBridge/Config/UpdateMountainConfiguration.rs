//! # LibraryMountain::IPC::ConfigurationBridge::Config::UpdateMountainConfiguration: update Mountain's configuration

impl IPCConfigurationBridge {
	/// Update Mountain's configuration
	pub(in crate::IPC::ConfigurationBridge) async fn UpdateMountainConfiguration(
		&self,

		config: serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating Mountain configuration"
		);

		// Validate configuration before updating
		M!(Guard(
			self.ValidateConfiguration(&config),
			"Invalid configuration data".to_string()
		));

		let config_provider: Arc<
			dyn Configuration::Provider::ConfigurationProvider,
		> = self.runtime.Environment.Require();

		// Update configuration values
		match config.as_object() {
			Some(obj) => {
				for (key, value) in obj {
					config_provider
						.UpdateConfigurationValue(
							key.clone(),
							value.clone(),
							Target::Enum::User,
							Overrides::DTOOverrides::default(),
							None,
						)
						.await
						.map_err(|e| {
							format!(
								"Failed to update configuration key {}: {}",
								key, e
							)
						})?;
				}
			},

			None => {},
		}

		Ok(())
	}
}

use super::*;

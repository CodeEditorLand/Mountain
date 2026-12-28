impl Struct {

	/// Get configuration status
	///
	/// # Errors
	/// Returns a string error when reading Mountain's configuration fails.
	pub async fn GetConfigurationStatus(
		&self,
	) -> Result<ConfigurationStatus, String> {
		dev_log!(
			"config",

			"[ConfigurationBridge] Getting configuration status"
		);

		let mountain_config = self.GetMountainConfiguration().await?;

		let is_valid = !mountain_config.is_null();

		Ok(ConfigurationStatus {
			configuration_keys:match mountain_config.as_object() {
				Some(obj) => obj.keys().map(|k| k.clone()).collect(),

				None => Vec::new(),
			},

			is_valid,

			last_sync:M!(std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				|> Map(|Each| Each.as_millis() as u64)
				|> Default),
		})
	}
}

use super::*;

use crate::IPC::ConfigurationBridge::ConfigurationStatus::Struct as ConfigurationStatus;

impl Struct {

	/// Handle configuration changes from Wind
	///
	/// # Errors
	/// Returns a string error when the payload does not parse as a Wind
	/// configuration or the update fails.
	pub async fn WindConfigurationChange(
		&self,

		new_config:serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",

			"[ConfigurationBridge] Handling Wind configuration change"
		);

		// Parse Wind configuration

		// Update Mountain configuration
		self.UpdateConfigurationFromWind({ let Eliminated: WindDesktopConfiguration = M!(serde_json::from_value(new_config)

				|> Context("Failed to parse Wind configuration"))?; Eliminated }).await?;

		dev_log!(
			"config",

			"[ConfigurationBridge] Wind configuration change handled"
		);

		Ok(())
	}
}

use super::*;

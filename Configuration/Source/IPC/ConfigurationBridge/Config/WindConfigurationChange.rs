//! # LibraryMountain::IPC::ConfigurationBridge::Config::WindConfigurationChange: handle configuration changes from Wind

impl IPCConfigurationBridge {
	/// Handle configuration changes from Wind
	///
	/// # Errors
	/// Returns a string error when the payload does not parse as a Wind
	/// configuration or the update fails.
	///
	/// The payload value is checked through `Hosted::Boundary::Check::Fn` with
	/// the shared default bounds before deserialising into
	/// `WindDesktopConfiguration`; boundary-rejected and shape-mismatched
	/// payloads keep the `"Failed to parse Wind configuration: <cause>"`
	/// prefix.
	pub async fn WindConfigurationChange(
		&self,

		new_config: serde_json::Value,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Handling Wind configuration change"
		);

		// Parse Wind configuration

		// Update Mountain configuration
		let Limit = Hosted::Boundary::Limit::Default();

		Hosted::Boundary::Check::Fn(&new_config, &Limit).map_err(|Error| {
			format!("Failed to parse Wind configuration: {Error}")
		})?;

		let Eliminated: WindDesktopConfiguration =
			Deserialize::deserialize(new_config).map_err(|Error| {
				format!("Failed to parse Wind configuration: {Error}")
			})?;

		self.UpdateConfigurationFromWind(Eliminated).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Wind configuration change handled"
		);

		Ok(())
	}
}

use serde::Deserialize;

use super::*;

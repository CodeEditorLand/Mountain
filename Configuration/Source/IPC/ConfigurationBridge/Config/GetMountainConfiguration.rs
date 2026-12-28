impl Struct {

	/// Get Mountain's current configuration
	pub(in crate::IPC::ConfigurationBridge) async fn GetMountainConfiguration(
		&self,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",

			"[ConfigurationBridge] Getting Mountain configuration"
		);

		let config_provider:Arc<dyn Configuration::Provider::Trait> =
			self.runtime.Environment.Require();

		Ok(M!(config_provider
			.GetConfigurationValue(None, Overrides::Struct::default())
			.await
			|> Context("Failed to get Mountain configuration"))?)
	}
}

use super::*;

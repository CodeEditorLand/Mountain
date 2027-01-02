//! # LibraryMountain::IPC::WindServiceAdapters::WindConfigurationService::GetValue: reads the value of `key` with default overrides

impl WindServiceAdaptersWindConfigurationService {
	/// Reads the value of `key` with default overrides.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the read fails.
	pub async fn GetValue(
		&self,

		key: String,
	) -> Result<serde_json::Value, String> {
		M!(self
			.provider
			.GetConfigurationValue(
				Some(key.to_string()),

				Overrides::DTOOverrides::default(),
			)
			.await
			|> Text)
	}
}

use super::*;

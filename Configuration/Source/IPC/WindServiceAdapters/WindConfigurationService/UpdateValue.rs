//! # LibraryMountain::IPC::WindServiceAdapters::WindConfigurationService::UpdateValue: writes `value` for `key` to user settings with default overrides

impl WindServiceAdaptersWindConfigurationService {
	/// Writes `value` for `key` to user settings with default overrides.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the write fails.
	pub async fn UpdateValue(
		&self,

		key: String,

		value: serde_json::Value,
	) -> Result<(), String> {
		M!(self
			.provider
			.UpdateConfigurationValue(
				key,

				value,

				Target::Enum::User,

				Overrides::DTOOverrides::default(),

				None,
			)
			.await
			|> Text)
	}
}

use super::*;

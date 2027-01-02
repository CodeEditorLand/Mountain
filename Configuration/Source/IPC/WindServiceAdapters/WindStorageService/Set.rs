//! # LibraryMountain::IPC::WindServiceAdapters::WindStorageService::Set: writes `value` to `key` in workspace scope

impl WindServiceAdaptersWindStorageService {
	/// Writes `value` to `key` in workspace scope.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the write fails.
	pub async fn set(
		&self,

		key: String,

		value: serde_json::Value,
	) -> Result<(), String> {
		self.provider
			.UpdateStorageValue(false, key.to_string(), Some(value))
			.await
			.map_err(|e: Error_Common::ErrorCommon| e.to_string())
	}
}

use super::*;

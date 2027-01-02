//! # LibraryMountain::IPC::WindServiceAdapters::WindStorageService::Get: reads the value stored at `key` in workspace scope

impl WindServiceAdaptersWindStorageService {
	/// Reads the value stored at `key` in workspace scope.
	///
	/// # Errors
	///
	/// Returns `"Storage key not found"` when the key is absent, or the
	/// provider's error stringified when the read fails.
	pub async fn get(&self, key: String) -> Result<serde_json::Value, String> {
		Ok(self
			.provider
			.GetStorageValue(false, &key)
			.await
			.map_err(|e: Error_Common::ErrorCommon| e.to_string())?
			.ok_or_else(|| "Storage key not found".to_string())?)
	}
}

use super::*;

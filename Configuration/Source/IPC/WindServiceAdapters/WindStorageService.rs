//! # Mountain::IPC::WindServiceAdapters::WindStorageService: storage adapter
//!
//! ## Contract
//!
//! - `new(provider:Arc<dyn Storage::Provider::Trait>) -> Self`: stores the
//!   injected storage provider.
//! - `get(key:String) -> Result<serde_json::Value, String>`: reads `key` from
//!   workspace scope (`IsGlobalScope = false`).
//! - `set(key:String, value:serde_json::Value) -> Result<(), String>`: writes
//!   `key` in workspace scope.
//! - Refuses a missing key with `"Storage key not found"` and provider failures
//!   as stringified errors (mechanism: `Result` / `ok_or_else` / `map_err`).
//!
//! ## Limits
//!
//! - Operates only in workspace scope; no global-scope operations.
//! - Does not enumerate keys or validate key names.

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	Storage,
	Storage::Provider::Trait as _,
};

/// Wind-shaped storage service backed by a storage provider.
pub struct Struct {
	/// Storage provider used for workspace-scope reads and writes.
	pub(super) provider:Arc<dyn Storage::Provider::Trait>,
}

impl Struct {
	/// Creates a storage service over `provider`.
	pub fn new(provider:Arc<dyn Storage::Provider::Trait>) -> Self {
		Self { provider }
	}

	/// Reads the value stored at `key` in workspace scope.
	///
	/// # Errors
	///
	/// Returns `"Storage key not found"` when the key is absent, or the
	/// provider's error stringified when the read fails.
	pub async fn get(&self, key:String) -> Result<serde_json::Value, String> {
		let value = self
			.provider
			.GetStorageValue(false, &key)
			.await
			.map_err(|e:Error_Common::Enum| e.to_string())?
			.ok_or_else(|| "Storage key not found".to_string())?;

		Ok(value)
	}

	/// Writes `value` to `key` in workspace scope.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the write fails.
	pub async fn set(
		&self,

		key:String,

		value:serde_json::Value,
	) -> Result<(), String> {
		self.provider
			.UpdateStorageValue(false, key.to_string(), Some(value))
			.await
			.map_err(|e:Error_Common::Enum| e.to_string())
	}
}

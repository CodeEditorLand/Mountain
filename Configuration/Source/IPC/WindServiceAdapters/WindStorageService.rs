//! # Mountain::IPC::WindServiceAdapters::WindStorageService
//!
//! ## What this is
//!
//! Wind-shaped storage service: `get`/`set` against the injected
//! `Storage::Provider::Trait` in workspace scope (`false`).
//!
//! ## What it refuses
//!
//! - A missing key: `"Storage key not found"`; provider errors: stringified.

use std::sync::Arc;

use CommonLibrary::{Error::Common, Storage, Storage::Provider::Trait as _};

pub struct Struct {
	pub(super) provider:Arc<dyn Storage::Provider::Trait>,
}

impl Struct {
	pub fn new(provider:Arc<dyn Storage::Provider::Trait>) -> Self {
		Self { provider }
	}

	pub async fn get(&self, key:String) -> Result<serde_json::Value, String> {
		let value = self
			.provider
			.GetStorageValue(false, &key)
			.await
			.map_err(|e:Common::Enum| e.to_string())?
			.ok_or_else(|| "Storage key not found".to_string())?;

		Ok(value)
	}

	pub async fn set(
		&self,

		key:String,

		value:serde_json::Value,
	) -> Result<(), String> {
		self.provider
			.UpdateStorageValue(false, key.to_string(), Some(value))
			.await
			.map_err(|e:Common::Enum| e.to_string())
	}
}

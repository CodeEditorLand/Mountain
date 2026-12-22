//! # LibraryMountain::IPC::WindServiceAdapters::WindConfigurationService: config
//!
//! ## Contract
//!
//! - `new(provider:Arc<dyn Configuration::Provider::Trait>) -> Self`: stores
//!   the injected configuration provider.
//! - `GetValue(key:String) -> Result<serde_json::Value, String>`: reads `key`
//!   with `Overrides::Struct::default()` and stringifies provider errors.
//! - `UpdateValue(key:String, value:serde_json::Value) -> Result<(), String>`:
//!   writes `value` to `Target::Enum::User` with default overrides and
//!   stringifies provider errors.
//! - Refuses provider failures as `Err(String)` (mechanism: `Result` /
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not select a target other than user or expose scope overrides.
//! - Does not cache values or validate keys and values.

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::Trait as _,
	},
};

/// Wind-shaped configuration service backed by a configuration provider.
pub struct Struct {

	/// Configuration provider used for reads and writes.
	pub(super) provider:Arc<dyn Configuration::Provider::Trait>,
}

impl Struct {

	/// Creates a service over `provider`.
	pub fn new(provider:Arc<dyn Configuration::Provider::Trait>) -> Self {
		Self { provider }
	}

	/// Reads the value of `key` with default overrides.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the read fails.
	pub async fn GetValue(
		&self,

		key:String,
	) -> Result<serde_json::Value, String> {
		M!(self
			.provider
			.GetConfigurationValue(
				Some(key.to_string()),

				Overrides::Struct::default(),
			)
			.await
			|> Text)
	}

	/// Writes `value` for `key` to user settings with default overrides.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the write fails.
	pub async fn UpdateValue(
		&self,

		key:String,

		value:serde_json::Value,
	) -> Result<(), String> {
		M!(self
			.provider
			.UpdateConfigurationValue(
				key,

				value,

				Target::Enum::User,

				Overrides::Struct::default(),

				None,
			)
			.await
			|> Text)
	}
}

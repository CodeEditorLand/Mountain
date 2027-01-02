//! # LibraryMountain::IPC::WindServiceAdapters::WindConfigurationService: wind-shaped configuration service backed by a configuration provider
//!
//! ## Contract
//!
//! - `new(provider:Arc<dyn Configuration::Provider::Trait>) -> Self`: stores
//!   the injected configuration provider.
//! - `GetValue(key:String) -> Result<serde_json::Value, String>`: reads `key`
//!   with `Overrides::DTOOverrides::default()` and stringifies provider errors.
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

pub mod New;

pub mod GetValue;

pub mod UpdateValue;

/// Wind-shaped configuration service backed by a configuration provider.
pub struct WindServiceAdaptersWindConfigurationService {
	/// Configuration provider used for reads and writes.
	pub(in crate::IPC::WindServiceAdapters) provider:
		Arc<dyn Configuration::Provider::ConfigurationProvider>,
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::ConfigurationProvider as _,
	},
};

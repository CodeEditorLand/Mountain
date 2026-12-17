//! # Mountain::IPC::WindServiceAdapters::WindConfigurationService
//!
//! ## What this is
//!
//! Wind-shaped configuration service: `GetValue`/`UpdateValue` over the
//! injected `Configuration::Provider::Trait`; writes default to the user target
//! with `Overrides::Struct::default()` resolving the active scope.
//!
//! ## What it refuses
//!
//! - Nothing locally: provider errors are stringified.

use std::sync::Arc;

use CommonLibrary::{
	Configuration,
	Configuration::{
		DTO::{Overrides, Target},
		Provider::Trait as _,
	},
};

pub struct Struct {
	pub(super) provider:Arc<dyn Configuration::Provider::Trait>,
}

impl Struct {
	pub fn new(provider:Arc<dyn Configuration::Provider::Trait>) -> Self {
		Self { provider }
	}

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

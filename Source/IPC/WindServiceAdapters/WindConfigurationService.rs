//! Wind-shaped configuration service - read / write of
//! configuration values via the injected
//! `ConfigurationProvider` trait. Defaults to user-target
//! writes; `Overrides::Struct::default()` resolves to
//! the active scope.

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

	pub async fn get_value(
		&self,

		key:String,
	) -> Result<serde_json::Value, String> {
		self.provider
			.GetConfigurationValue(
				Some(key.to_string()),
				Overrides::Struct::default(),
			)
			.await
			.map_err(|e| e.to_string())
	}

	pub async fn update_value(
		&self,

		key:String,

		value:serde_json::Value,
	) -> Result<(), String> {
		self.provider
			.UpdateConfigurationValue(
				key,
				value,
				Target::Enum::User,
				Overrides::Struct::default(),
				None,
			)
			.await
			.map_err(|e| e.to_string())
	}
}

//! # Mountain::Environment::ConfigurationProvider
//!
//! ## What this is
//!
//! `Configuration::Provider::Trait` and `Configuration::Inspector::Trait` for
//! `MountainEnvironment`: the single impl block delegates to private helper
//! modules `GetValue` (merged-cache read), `UpdateValue` (persist + re-merge),
//! `InspectValue` (per-scope introspection) and public `Loading`
//! (parse/cache/merge).
//!
//! ## What it refuses
//!
//! - Nothing at this level: helper errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{
	Configuration,
	Configuration::{
		DTO::{InspectResult, Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Error::Common,
};
use async_trait::async_trait;

// Private helper modules (not re-exported)
mod GetValue;

mod UpdateValue;

mod InspectValue;

/// Configuration loading — parses, caches, and merges configuration files from
/// disk.
///
/// Exposed publicly for external callers like `ConfigurationInitialize`.
pub mod Loading; // Make public for external callers like ConfigurationInitialize

#[async_trait]
impl Configuration::Provider::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	async fn GetConfigurationValue(
		&self,

		Section:Option<String>,

		Overrides:Overrides::Struct,
	) -> Result<serde_json::Value, Common::Enum> {
		GetValue::get_configuration_value(self, Section, Overrides).await
	}

	async fn UpdateConfigurationValue(
		&self,

		Key:String,

		Value:serde_json::Value,

		Target:Target::Enum,

		Overrides:Overrides::Struct,

		ScopeToLanguage:Option<bool>,
	) -> Result<(), Common::Enum> {
		UpdateValue::update_configuration_value(
			self,
			Key,
			Value,
			Target,
			Overrides,
			ScopeToLanguage,
		)
		.await
	}
}

#[async_trait]
impl Configuration::Inspector::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	async fn InspectConfigurationValue(
		&self,

		Key:String,

		Overrides:Overrides::Struct,
	) -> Result<Option<InspectResult::Struct>, Common::Enum> {
		InspectValue::inspect_configuration_value(self, Key, Overrides).await
	}
}

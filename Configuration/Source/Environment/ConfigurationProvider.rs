//! # LibraryMountain::Environment::ConfigurationProvider: configuration provider
//!
//! ## Contract
//!
//! - `Configuration::Provider::Trait` and `Configuration::Inspector::Trait` for
//!   `MountainEnvironment`: the two impl blocks delegate to `GetValue`
//!   (merged-cache read), `UpdateValue` (persist + re-merge), `InspectValue`
//!   (per-scope introspection) and the public `Loading` module
//!   (parse/cache/merge).
//! - `MUST` expose `Loading` publicly for external callers such as
//!   `ConfigurationInitialize`; the other helpers stay private.
//! - `MUST` propagate helper errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level: each helper owns its read, write, inspect or load
//!   mechanism.
//!
//! Cohesive mechanism: the two trait impls delegate to GetValue, UpdateValue,
//! InspectValue and Loading; splitting them would separate one provider
//! surface.

use Common::{
	Configuration,
	Configuration::{
		DTO::{InspectResult, Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Error::Common as Error_Common,
};

use async_trait::async_trait;

/// Merged-cache reads for `GetConfigurationValue`.
mod GetValue;

/// File writes and re-merge for `UpdateConfigurationValue`.
mod UpdateValue;

/// Per-scope introspection for `InspectConfigurationValue`.
mod InspectValue;

/// Configuration loading: parses, caches, and merges configuration files from
/// disk for external callers such as `ConfigurationInitialize`.
pub mod Loading;

#[async_trait]
impl Configuration::Provider::Trait
	for crate::Environment::MountainEnvironment::MountainEnvironment
{

	/// Reads a configuration value for `Section` with `Overrides`.
	async fn GetConfigurationValue(
		&self,

		Section:Option<String>,

		Overrides:Overrides::Struct,
	) -> Result<serde_json::Value, Error_Common::Enum> {
		GetValue::GetConfigurationValue(self, Section, Overrides).await
	}

	/// Updates a configuration value for `Target` with `Overrides`.
	async fn UpdateConfigurationValue(
		&self,

		Key:String,

		Value:serde_json::Value,

		Target:Target::Enum,

		Overrides:Overrides::Struct,

		ScopeToLanguage:Option<bool>,
	) -> Result<(), Error_Common::Enum> {
		UpdateValue::UpdateConfigurationValue(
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

	/// Inspects a configuration value for `Key` with `Overrides`.
	async fn InspectConfigurationValue(
		&self,

		Key:String,

		Overrides:Overrides::Struct,
	) -> Result<Option<InspectResult::Struct>, Error_Common::Enum> {
		InspectValue::InspectConfigurationValue(self, Key, Overrides).await
	}
}

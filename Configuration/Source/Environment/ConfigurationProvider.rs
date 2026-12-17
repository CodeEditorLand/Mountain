//! # ConfigurationProvider (Environment)
//!
//! Implements `ConfigurationProvider` and `ConfigurationInspector` traits,
//! managing all application settings across multiple scopes (Default, User,
//! Workspace, Folder). It handles the configuration cascade, merging settings
//! from various sources in the correct precedence order.
//!
//! ## Implementation Strategy
//!
//! The trait implementation is split across multiple helper modules for
//! maintainability:
//! - `GetValue`: `GetConfigurationValue` - retrieval from merged cache
//! - `UpdateValue`: `UpdateConfigurationValue` - persistence and re-merge
//! - `InspectValue`: `InspectConfigurationValue` - introspection across
//! scopes
//! - `Loading`: `ReadAndParseConfigurationFile`,
//! `InitializeAndMergeConfigurations`
//!
//! The single `impl Configuration::Provider::Trait for MountainEnvironment`
//! block in this file delegates to those helper functions. This satisfies
//! Rust's orphan rules while keeping code organized.
//!
//! Schema index: `ConfigurationProvider` declares its child modules.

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

//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Contract::ImplConfigurationProvider: reads a configuration value for `Section` with `Overrides`

#[async_trait]
impl Configuration::Provider::ConfigurationProvider
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	/// Reads a configuration value for `Section` with `Overrides`.
	async fn GetConfigurationValue(
		&self,

		Section: Option<String>,

		Overrides: Overrides::DTOOverrides,
	) -> Result<serde_json::Value, Error_Common::ErrorCommon> {
		GetValue::GetConfigurationValue::Fn(self, Section, Overrides).await
	}

	/// Updates a configuration value for `Target` with `Overrides`.
	async fn UpdateConfigurationValue(
		&self,

		Key: String,

		Value: serde_json::Value,

		Target: Target::Enum,

		Overrides: Overrides::DTOOverrides,

		ScopeToLanguage: Option<bool>,
	) -> Result<(), Error_Common::ErrorCommon> {
		UpdateValue::UpdateConfigurationValue::Fn(
			self,
			Key,
			Value,
			Target,
			Overrides,
			ScopeToLanguage,
		)
		.await
	}

	/// Subscribes `ListenerHandle` to workspace configuration changes.
	async fn OnDidChangeConfiguration(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"workspace.onDidChangeConfiguration",

			ListenerHandle,
		);

		Ok(())
	}
}

use Common::{
	Configuration,
	Configuration::{
		DTO::{InspectResult, Overrides, Target},
		Inspector::ConfigurationInspector as _,
		Provider::ConfigurationProvider as _,
	},
	Error::Common as Error_Common,
};
use async_trait::async_trait;

use super::super::{GetValue, UpdateValue};

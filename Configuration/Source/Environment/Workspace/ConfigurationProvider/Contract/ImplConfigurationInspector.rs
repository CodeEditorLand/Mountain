//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Contract::ImplConfigurationInspector: inspects a configuration value for `Key` with `Overrides`

#[async_trait]
impl Configuration::Inspector::ConfigurationInspector
	for crate::Environment::MountainEnvironment::MountainEnvironment
{
	/// Inspects a configuration value for `Key` with `Overrides`.
	async fn InspectConfigurationValue(
		&self,

		Key: String,

		Overrides: Overrides::DTOOverrides,
	) -> Result<
		Option<InspectResult::DTOInspectResult>,
		Error_Common::ErrorCommon,
	> {
		InspectValue::InspectConfigurationValue(self, Key, Overrides).await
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

use super::super::InspectValue;

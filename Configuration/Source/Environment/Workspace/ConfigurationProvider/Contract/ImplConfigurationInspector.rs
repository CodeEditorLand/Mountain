//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Contract::ImplConfigurationInspector: leaf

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

use super::super::InspectValue;

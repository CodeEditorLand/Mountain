//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Registration::RegisterProvider: fn

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

/// Registers a provider and returns its minted handle.
pub(in crate::Environment::Language::LanguageFeatureProvider) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	side_car_identifier:String,

	provider_type:ProviderType::Enum,

	selector_dto:Value,

	extension_identifier_dto:Value,

	options_dto:Option<Value>,
) -> Result<u32, Error_Common::Enum> {
	let handle = Environment.ApplicationState.GetNextProviderHandle();

	let new_registration = ProviderRegistrationDTO {
		ExtensionIdentifier:extension_identifier_dto,

		Handle:handle,

		Options:options_dto,

		ProviderType:provider_type,

		Selector:selector_dto,

		SideCarIdentifier:side_car_identifier,
	};

	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.insert(u64::from(handle), new_registration);

	if let Some(Kind) = Lifecycle::Types::Kind::Enum::FromProvider(provider_type) {
		Lifecycle::ProviderRegistered(handle, Kind);
	}

	Ok(handle)
}

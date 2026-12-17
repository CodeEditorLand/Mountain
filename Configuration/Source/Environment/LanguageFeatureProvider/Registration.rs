//! # Mountain::Environment::LanguageFeatureProvider::Registration
//!
//! ## What this is
//!
//! Provider registration and unregistration logic: `RegisterProvider` mints a
//! handle via `GetNextProviderHandle` and inserts a `ProviderRegistrationDTO`
//! into `LanguageProviders`; `UnregisterProvider` removes it by handle.
//!
//! ## What it refuses
//!
//! - Unregistering an unknown handle: logged as a warning; returns `Ok(())`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

pub(super) async fn RegisterProvider(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	side_car_identifier:String,

	provider_type:ProviderType::Enum,

	selector_dto:Value,

	extension_identifier_dto:Value,

	options_dto:Option<Value>,
) -> Result<u32, Common::Enum> {
	let handle = environment.ApplicationState.GetNextProviderHandle();

	let new_registration = ProviderRegistrationDTO {
		Handle:handle,

		ProviderType:provider_type,

		Selector:selector_dto,

		SideCarIdentifier:side_car_identifier,

		ExtensionIdentifier:extension_identifier_dto,

		Options:options_dto,
	};

	let _ = environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.insert(u64::from(handle), new_registration);

	Ok(handle)
}

pub(super) async fn UnregisterProvider(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	handle:u32,
) -> Result<(), Common::Enum> {
	if environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.remove(&u64::from(handle))
		.is_none()
	{
		dev_log!(
			"extensions",
			"warn: Attempted to unregister non-existent provider handle: {}",
			handle
		);
	}

	Ok(())
}

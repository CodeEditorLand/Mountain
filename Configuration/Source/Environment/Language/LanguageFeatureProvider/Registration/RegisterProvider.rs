//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Registration::RegisterProvider: registers a provider and returns its minted handle

/// Registers a provider and returns its minted handle.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	side_car_identifier: String,

	provider_type: ProviderType::DTOProviderType,

	selector_dto: Value,

	extension_identifier_dto: Value,

	options_dto: Option<Value>,
) -> Result<u32, Error_Common::ErrorCommon> {
	#[cfg(not(feature = "ReactorRegistry"))]
	let handle = Environment.ApplicationState.GetNextProviderHandle();

	#[cfg(feature = "ReactorRegistry")]
	let handle = Environment.ApplicationState.GetNextProviderHandle().await;

	let new_registration = ProviderRegistrationDTO {
		ExtensionIdentifier: extension_identifier_dto,

		Handle: handle,

		Options: options_dto,

		ProviderType: provider_type,

		Selector: selector_dto,

		SideCarIdentifier: side_car_identifier,
	};

	#[cfg(not(feature = "ReactorExtensionState"))]
	let Accepted = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(handle, new_registration);

	#[cfg(feature = "ReactorExtensionState")]
	let Accepted = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.RegisterProvider(handle, new_registration)
		.await;

	if !Accepted {
		return Err(Error_Common::ErrorCommon::ProviderRegistration {
			ProviderType: format!("{:?}", provider_type),

			Reason: "provider handle already registered by another owner"
				.to_string(),
		});
	}

	if let Some(Kind) =
		Lifecycle::Types::Kind::TypesKindEnum::FromProvider(provider_type)
	{
		Lifecycle::ProviderRegistered(handle, Kind);
	}

	// Runtime effect ledger: one ProviderRegistered effect per accepted
	// provider handle; a duplicate handle increments the retained count and is
	// reported as a double effect.
	let HandleText = handle.to_string();

	Common::Effect::Ledger::Record(
		Common::Effect::Ledger::Kind::ProviderRegistered,
		&HandleText,
		&HandleText,
	);

	Ok(handle)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

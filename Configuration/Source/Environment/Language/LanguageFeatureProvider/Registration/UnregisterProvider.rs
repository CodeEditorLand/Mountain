//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Registration::UnregisterProvider: fn

/// Removes the provider registered under `handle`, warning when none exists.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	handle:u32,
) -> Result<(), Error_Common::Enum> {

	#[cfg(not(feature = "ReactorExtensionState"))]
	let Removed = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.remove(&u64::from(handle))
		.is_some();

	#[cfg(feature = "ReactorExtensionState")]
	let Removed = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.UnregisterProvider(handle)
		.await;

	if !Removed {
		dev_log!(
			"extensions",

			"warn: Attempted to unregister non-existent provider handle: {}",

			handle
		);
	}

	Lifecycle::ProviderUnregistered(handle);

	Ok(())
}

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

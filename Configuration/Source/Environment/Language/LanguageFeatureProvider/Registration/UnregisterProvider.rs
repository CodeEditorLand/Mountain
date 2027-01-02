//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Registration::UnregisterProvider: removes the provider registered under `handle`, warning when none exists

/// Removes the provider registered under `handle`, warning when none exists.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	handle: u32,
) -> Result<(), Error_Common::ErrorCommon> {
	#[cfg(not(feature = "ReactorExtensionState"))]
	let Removed = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.UnregisterProvider(handle);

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
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::OptionsOf: fn

/// Returns the provider's `Options` object.
pub(crate) fn Fn(DTO:&ProviderRegistrationDTO) -> Option<&Value> {

	DTO.Options.as_ref()
}


use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

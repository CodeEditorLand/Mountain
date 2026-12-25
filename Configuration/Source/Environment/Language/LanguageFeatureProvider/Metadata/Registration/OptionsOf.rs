//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::OptionsOf: fn

/// Returns the provider's `Options` object.
pub(crate) fn Fn(Dto:&ProviderRegistrationDTO) -> Option<&Value> {
	Dto.Options.as_ref()
}

use std::collections::BTreeSet;

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::OptionsOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Returns the provider's `Options` object.
pub(in super::super) fn Fn(Dto:&ProviderRegistrationDTO) -> Option<&Value> {
	Dto.Options.as_ref()
}

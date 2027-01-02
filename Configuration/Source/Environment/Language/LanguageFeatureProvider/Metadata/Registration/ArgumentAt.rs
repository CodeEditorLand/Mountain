//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::ArgumentAt: reads one positional registration argument

/// Reads one positional registration argument.
pub(crate) fn Fn(Options: &Value, Index: usize) -> Option<&Value> {
	ArgumentsOf::Fn(Options).and_then(|Arguments| Arguments.get(Index))
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::ArgumentsOf;

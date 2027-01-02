//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::ArgumentsOf: returns the positional `arguments` array stored by the MainThread registration effect

/// Returns the positional `arguments` array stored by the MainThread
/// registration effect.
pub(crate) fn Fn(Options: &Value) -> Option<&Vec<Value>> {
	Options.get("arguments").and_then(Value::as_array)
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

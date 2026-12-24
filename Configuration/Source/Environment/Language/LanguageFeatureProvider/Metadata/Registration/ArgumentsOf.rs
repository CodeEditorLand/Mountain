//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::ArgumentsOf: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Returns the positional `arguments` array stored by the MainThread
/// registration effect.
pub(in super::super) fn Fn(Options:&Value) -> Option<&Vec<Value>> {
	Options.get("arguments").and_then(Value::as_array)
}

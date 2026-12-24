//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Registration::ArgumentAt: fn

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::ArgumentsOf;

/// Reads one positional registration argument.
pub(in super::super) fn Fn(Options:&Value, Index:usize) -> Option<&Value> {
	ArgumentsOf::Fn(Options).and_then(|Arguments| Arguments.get(Index))
}

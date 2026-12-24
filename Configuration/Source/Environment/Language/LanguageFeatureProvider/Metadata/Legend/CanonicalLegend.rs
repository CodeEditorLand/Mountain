//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalLegend: fn

/// Returns the canonical legend as a JSON object.
pub(crate) fn Fn() -> Value {
	json!({
		"tokenModifiers": CanonicalTokenModifiers::Const,
		"tokenTypes": CanonicalTokenTypes::Const,
	})
}

use std::collections::BTreeSet;
use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::CanonicalTokenModifiers;
use super::super::CanonicalTokenTypes;

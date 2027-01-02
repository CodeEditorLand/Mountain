//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalLegend: returns the canonical legend as a JSON object

/// Returns the canonical legend as a JSON object.
pub(crate) fn Fn() -> Value {
	json!({
		"tokenModifiers": CanonicalTokenModifiers::Const,
		"tokenTypes": CanonicalTokenTypes::Const,
	})
}

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
use super::super::{CanonicalTokenModifiers, CanonicalTokenTypes};

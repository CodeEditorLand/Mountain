//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalTokenTypes: const

/// Canonical semantic-token types shared with Sky's `getLegend()`.
pub(crate) const Const: &[&str] =
	Common::LanguageFeature::DTO::SemanticTokenLegend::Const.TokenTypes;

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

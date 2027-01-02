//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalTokenModifiers: const

/// Canonical semantic-token modifiers shared with Sky's `getLegend()`.
pub(crate) const Const: &[&str] =
	Common::LanguageFeature::DTO::SemanticTokenLegend::Const.TokenModifiers;

use serde_json::{Value, json};
use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

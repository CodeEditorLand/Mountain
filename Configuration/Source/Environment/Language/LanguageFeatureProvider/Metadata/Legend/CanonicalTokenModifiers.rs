//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalTokenModifiers: const

/// Canonical semantic-token modifiers shared with Sky's `getLegend()`.
pub(crate) const Const:&[&str] = &[
	"declaration",

	"definition",

	"readonly",

	"static",

	"deprecated",

	"abstract",

	"async",

	"modification",

	"documentation",

	"defaultLibrary",
];

use std::collections::BTreeSet;

use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

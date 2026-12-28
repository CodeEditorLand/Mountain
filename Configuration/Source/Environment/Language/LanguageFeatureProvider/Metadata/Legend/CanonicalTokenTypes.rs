//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Metadata::Legend::CanonicalTokenTypes: const

/// Canonical semantic-token types shared with Sky's `getLegend()`.
pub(crate) const Const:&[&str] = &[
	"namespace",

	"type",

	"class",

	"enum",

	"interface",

	"struct",

	"typeParameter",

	"parameter",

	"variable",

	"property",

	"enumMember",

	"decorator",

	"event",

	"function",

	"method",

	"macro",

	"label",

	"comment",

	"string",

	"keyword",

	"number",

	"regexp",

	"operator",

	"member",
];

use std::collections::BTreeSet;

use serde_json::{Value, json};

use Common::LanguageFeature::DTO::ProviderType;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

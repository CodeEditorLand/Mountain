//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::Resolution: leaf

/// A resolved generated (or authored override) surface row.
#[cfg(feature = "Water_Generated")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Matched VS Code surface.
	pub Surface:&'static str,

	/// Tile id.
	pub Tile:&'static str,

	/// Match kind.
	pub Match:&'static str,

	/// Dispatch provider (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider:&'static str,

	/// Row state (`ProductTile` or `Override`).
	pub State:&'static str,
}

use std::collections::BTreeSet;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

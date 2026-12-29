//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveRow: leaf

/// Resolves a surface row, preferring the authored `Override` table when
/// `Surface_Override` is enabled and falling back to the generated table.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface:&str) -> Option<Resolution> {
	#[cfg(feature = "Surface_Override")]
	if let Some(Row) = crate::TileSet::Query::Find::Fn::<
		crate::TileSet::Override::Struct,
	>(Surface)
	{
		return Some(Resolution {
			Surface:Row.Surface,
			Tile:Row.Tile,
			Match:Row.Match,
			Provider:Row.Provider,
			State:Row.State,
		});
	}

	crate::TileSet::Query::Find::Fn::<crate::TileSet::Generated::Struct>(
		Surface,
	)
	.map(|Row| {
		Resolution {
			Surface:Row.Surface,
			Tile:Row.Tile,
			Match:Row.Match,
			Provider:Row.Provider,
			State:Row.State,
		}
	})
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
use super::Resolution::Struct as Resolution;

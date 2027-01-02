//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveRow: resolves a canonical surface row, preferring the authored `Override` layer when `Surface_Override` is enabled, else the generated layer

/// Resolves a canonical surface row, preferring the authored `Override` layer
/// when `Surface_Override` is enabled and falling back to the generated layer.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(Surface: &str) -> Option<&'static Common::Notice::SurfaceDescriptor> {
	#[cfg(feature = "Surface_Override")]
	if let Some(Row) = crate::TileSet::Query::Find::Fn::<
		crate::TileSet::Override::TileSetOverride,
	>(Surface)
	{
		return Some(*Row);
	}

	crate::TileSet::Query::Find::Fn::<crate::TileSet::Generated::TileSetGenerated>(Surface)
		.map(|Row| *Row)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

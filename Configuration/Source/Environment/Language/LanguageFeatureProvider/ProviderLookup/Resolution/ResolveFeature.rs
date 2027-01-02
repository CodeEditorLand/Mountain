//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveFeature: resolves the canonical surface row for a `ProviderType` through the feature map

/// Resolves the canonical surface row for a `ProviderType` through the feature
/// map.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(
	feature_type: ProviderType::DTOProviderType,
) -> Option<&'static Common::Notice::SurfaceDescriptor> {
	ResolveRow(ResolveSurface(feature_type)?)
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
use super::{
	ResolveRow::Fn as ResolveRow,
	ResolveSurface::Fn as ResolveSurface,
};

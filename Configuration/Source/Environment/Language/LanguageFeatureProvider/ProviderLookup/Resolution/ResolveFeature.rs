//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveFeature: leaf

/// Resolves the generated row for a `ProviderType` through the feature map.
#[cfg(feature = "Water_Generated")]
pub fn Fn(feature_type:ProviderType::Enum) -> Option<Resolution> {
	ResolveRow(ResolveSurface(feature_type)?)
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
use super::ResolveSurface::Fn as ResolveSurface;
use super::ResolveRow::Fn as ResolveRow;

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Native::ResolveNative: leaf

/// Resolves a `ProviderType` and replays its `Native` handler when the
/// resolved row is `Native`.
#[cfg(feature = "Water_Generated")]
pub fn Fn(
	feature_type:ProviderType::Enum,

	Args:&str,
) -> Option<Result<String, String>> {
	let Resolution = ResolveFeature(feature_type)?;

	(Resolution.Provider == "Native").then(|| {
		crate::Generated::Index::Contract::Registry::Native(
			Resolution.Surface,
			Args,
		)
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

use super::super::Resolution::Resolution::Struct as Resolution;
use super::super::Resolution::ResolveFeature::Fn as ResolveFeature;
use super::Native::Fn as Native;

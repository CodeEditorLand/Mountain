//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Native::Native: leaf

/// Replays a generated `Native` handler keyed by `(Surface, Args)`.
#[cfg(feature = "Water_Generated")]
pub fn Fn(Surface:&str, Args:&str) -> Result<String, String> {

	crate::Generated::Index::Contract::Registry::Native(Surface, Args)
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

use self::Fn as Native;

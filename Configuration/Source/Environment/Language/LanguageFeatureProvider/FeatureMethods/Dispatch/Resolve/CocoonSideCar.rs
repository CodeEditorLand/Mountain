//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::CocoonSideCar: const

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;
use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

/// The Cocoon sidecar that owns the extension host.
pub(in super::super) const Const:&str = "cocoon-main";

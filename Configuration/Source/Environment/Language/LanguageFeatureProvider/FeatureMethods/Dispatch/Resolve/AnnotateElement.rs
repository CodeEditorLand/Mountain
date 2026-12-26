//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::AnnotateElement: fn

/// Inserts `_providerHandle` into one object element.
pub(crate) fn Fn(Element:&mut Value, Handle:u32) {

	if let Some(Object) = Element.as_object_mut() {
		Object.insert("_providerHandle".to_string(), json!(Handle));
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

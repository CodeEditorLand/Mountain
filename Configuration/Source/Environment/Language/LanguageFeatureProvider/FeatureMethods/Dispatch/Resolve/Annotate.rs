//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::Annotate: adds `_providerHandle` to a reply without touching its payload fields

/// Adds `_providerHandle` to a reply without touching its payload fields.
pub(crate) fn Fn(Handle: u32, mut Reply: Value) -> Value {
	match &mut Reply {
		Value::Array(Items) => {
			for Item in Items {
				AnnotateElement::Fn(Item, Handle);
			}
		},

		Value::Object(Object) => {
			Object.insert("_providerHandle".to_string(), json!(Handle));

			for Key in [
				"items",
				"completions",
				"actions",
				"hints",
				"links",
				"symbols",
				"lenses",
				"edits",
			] {
				if let Some(Value::Array(Items)) = Object.get_mut(Key) {
					for Item in Items {
						AnnotateElement::Fn(Item, Handle);
					}
				}
			}
		},

		_ => {},
	}

	Reply
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::AnnotateElement;

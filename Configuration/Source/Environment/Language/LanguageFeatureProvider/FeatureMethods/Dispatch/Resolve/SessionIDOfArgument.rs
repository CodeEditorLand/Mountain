//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::SessionIDOfArgument: reads the session id from a resolve/release id argument

/// Reads the session id from a resolve/release id argument.
pub(crate) fn Fn(Kind: Lifecycle::Kind, Value: &Value) -> Option<u64> {
	match Kind {
		Lifecycle::Kind::WorkspaceSymbol | Lifecycle::Kind::CodeLens => {
			Value
				.get("cacheId")
				.and_then(Lifecycle::SessionIDOf)
				.or_else(|| Lifecycle::SessionIDOf(Value))
		},

		_ => {
			Lifecycle::SessionIDOf(Value).or_else(|| {
				Value.get("cacheId").and_then(Lifecycle::SessionIDOf)
			})
		},
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

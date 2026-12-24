//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::SessionIdOfArgument: fn

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;
use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

/// Reads the session id from a resolve/release id argument.
pub(in super::super) fn Fn(Kind:Lifecycle::Kind, Value:&Value) -> Option<u64> {
	match Kind {
		Lifecycle::Kind::WorkspaceSymbol | Lifecycle::Kind::CodeLens => {
			Value
				.get("cacheId")
				.and_then(Lifecycle::SessionIdOf)
				.or_else(|| Lifecycle::SessionIdOf(Value))
		},

		_ => {
			Lifecycle::SessionIdOf(Value).or_else(|| {
				Value.get("cacheId").and_then(Lifecycle::SessionIdOf)
			})
		},
	}
}

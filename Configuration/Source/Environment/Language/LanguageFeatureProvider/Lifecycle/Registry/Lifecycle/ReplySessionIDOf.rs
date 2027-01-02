//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ReplySessionIDOf: extracts the session id carried by a provide reply

/// Extracts the session id carried by a provide reply.
pub(crate) fn Fn(Kind: Kind, Reply: &Value) -> Option<u64> {
	match Reply {
		Value::Object(Object) => {
			(match Kind {
				Kind::InlineCompletion => {
					Object
						.get("pid")
						.or_else(|| Object.get("x"))
						.or_else(|| Object.get("cacheId"))
				},

				Kind::Completion => {
					Object
						.get("x")
						.or_else(|| Object.get("cacheId"))
						.or_else(|| Object.get("pid"))
				},

				_ => {
					Object
						.get("cacheId")
						.or_else(|| Object.get("pid"))
						.or_else(|| Object.get("x"))
						.or_else(|| Object.get("id"))
				},
			})
			.and_then(SessionIDOf)
		},

		Value::Array(Items) => {
			Items.iter().find_map(|Item| {
				Item.get("_cacheId")
					.and_then(SessionIDOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIDOf))
			})
		},

		_ => None,
	}
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use super::{
	super::super::Types::Kind::TypesKindEnum as Kind,
	SessionIDOf::Fn as SessionIDOf,
};

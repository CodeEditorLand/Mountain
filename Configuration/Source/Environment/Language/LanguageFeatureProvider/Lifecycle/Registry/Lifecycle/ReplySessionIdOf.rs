//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::ReplySessionIdOf: leaf

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use crate::dev_log;

use super::super::super::Types::Kind::Enum as Kind;
use super::SessionIdOf::Fn as SessionIdOf;
/// Extracts the session id carried by a provide reply.
pub(in crate::Environment::Language::LanguageFeatureProvider::Lifecycle) fn Fn(Kind:Kind, Reply:&Value) -> Option<u64> {
	match Reply {
		Value::Object(Object) => {
			let Candidate = match Kind {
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
			};

			Candidate.and_then(SessionIdOf)
		},

		Value::Array(Items) => {
			Items.iter().find_map(|Item| {
				Item.get("_cacheId")
					.and_then(SessionIdOf)
					.or_else(|| Item.get("cacheId").and_then(SessionIdOf))
			})
		},

		_ => None,
	}
}

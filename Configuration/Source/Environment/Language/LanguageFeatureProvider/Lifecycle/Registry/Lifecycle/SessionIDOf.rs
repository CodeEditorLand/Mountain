//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Lifecycle::Registry::Lifecycle::SessionIDOf: reads the first element of an id array (`[sessionId, itemId]`) or a bare numeric id

/// Reads the first element of an id array (`[sessionId, itemId]`) or a bare
/// numeric id.
pub(crate) fn Fn(Value: &Value) -> Option<u64> {
	match Value {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => Text.parse::<u64>().ok(),

		Value::Array(Items) => Items.first().and_then(SessionIDOf),

		_ => None,
	}
}

use std::sync::{LazyLock, Mutex};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::dev_log;
use self::Fn as SessionIDOf;

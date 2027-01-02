//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::ComponentsFromObject: builds URI components from an already-parsed JSON object

/// Builds URI components from an already-parsed JSON object.
pub(crate) fn Fn(Map: &serde_json::Map<String, Value>) -> Value {
	let Field = |Key: &str| -> String {
		Map.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
	};

	json!({
		"authority": Field("authority"),
		"fragment": Field("fragment"),
		"path": Field("path"),
		"query": Field("query"),
		"scheme": Field("scheme").to_ascii_lowercase(),
	})
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::super::State::Registry::Const as Registry;

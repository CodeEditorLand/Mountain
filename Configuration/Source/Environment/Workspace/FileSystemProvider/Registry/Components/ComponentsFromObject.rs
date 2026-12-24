//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::ComponentsFromObject: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::State::Registry::Const as Registry;
/// Builds URI components from an already-parsed JSON object.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) fn Fn(Map:&serde_json::Map<String, Value>) -> Value {
	let Field = |Key:&str| -> String {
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

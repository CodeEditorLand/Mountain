//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::TextField: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::State::Registry::Const as Registry;
/// Reads a string field from an object parameter, unwrapping `{ "value": ...
/// }`.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) fn Fn(Params:&Value, Key:&str) -> Option<String> {
	let Value::Object(Map) = Params else {
		return None;
	};

	match Map.get(Key)? {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Inner) => {
			Inner.get("value").and_then(Value::as_str).map(str::to_string)
		},

		_ => None,
	}
}

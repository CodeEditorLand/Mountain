//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::NumberValue: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::State::Registry::Const as Registry;
use self::Fn as NumberValue;
/// Reads a number, numeric string, or `{ "value": ... }` wrapper as `u64`.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) fn Fn(Raw:&Value) -> Option<u64> {
	match Raw {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => Text.trim().parse::<u64>().ok(),

		Value::Object(Map) => Map.get("value").and_then(NumberValue),

		_ => None,
	}
}

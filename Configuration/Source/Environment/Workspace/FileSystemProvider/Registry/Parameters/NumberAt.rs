//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::NumberAt: extracts a numeric field from an object or positional parameter

/// Extracts a numeric field from an object or positional parameter.
pub fn Fn(Params: &Value, Key: &str, Index: usize) -> Option<u64> {
	NumberValue(match Params {
		Value::Object(Map) => Map.get(Key),

		Value::Array(Items) => Items.get(Index),

		_ => None,
	}?)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::NumberValue::Fn as NumberValue;

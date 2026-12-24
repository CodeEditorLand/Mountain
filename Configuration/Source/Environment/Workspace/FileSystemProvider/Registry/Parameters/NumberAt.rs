//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Parameters::NumberAt: leaf

/// Extracts a numeric field from an object or positional parameter.
pub fn Fn(Params:&Value, Key:&str, Index:usize) -> Option<u64> {
	let Raw = match Params {
		Value::Object(Map) => Map.get(Key),

		Value::Array(Items) => Items.get(Index),

		_ => None,
	}?;

	NumberValue(Raw)
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::NumberValue::Fn as NumberValue;

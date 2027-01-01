//! # LibraryMountain::ExtensionManagement::Gallery::Sort::Sort_Value: Sort_Value

/// Lowercased text of one field, for client-side ordering.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Extension: &Value,

	Key: &str,
) -> String {
	Extension.get(Key).and_then(Value::as_str).unwrap_or("").to_lowercase()
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

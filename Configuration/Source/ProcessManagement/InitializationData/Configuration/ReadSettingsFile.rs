//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::ReadSettingsFile: settings file reader
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Value`: reads one settings file into a JSON object;
//!   missing, unreadable or non-object files yield `{}`.
//!
//! ## Limits
//!
//! - Synchronous read; does not cache.

use serde_json::Value;

/// Reads one settings file into a JSON object; missing, unreadable or
/// non-object files yield `{}`.
pub(in super::super) fn Fn(Path:Option<&std::path::Path>) -> Value {
	Path.and_then(|File| std::fs::read_to_string(File).ok())
		.and_then(|Text| serde_json::from_str::<Value>(&Text).ok())
		.filter(Value::is_object)
		.unwrap_or_else(|| Value::Object(serde_json::Map::new()))
}

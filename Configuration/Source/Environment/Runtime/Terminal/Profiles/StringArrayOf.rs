//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::StringArrayOf: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;
/// Reads a JSON string array (for example a profile's `args`).
pub(in crate::Environment::Runtime::Terminal) fn Fn(Value:Option<&Value>) -> Vec<String> {
	Value
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default()
}

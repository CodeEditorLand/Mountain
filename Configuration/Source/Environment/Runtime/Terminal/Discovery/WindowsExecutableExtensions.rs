//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::WindowsExecutableExtensions: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;
/// Returns the executable extensions probed on Windows, lower-cased.
pub(in crate::Environment::Runtime::Terminal) fn Fn() -> Vec<String> {
	let Raw = std::env::var("PATHEXT")
		.unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());

	let Extensions:Vec<String> = Raw
		.split(';')
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_lowercase())
		.collect();

	if Extensions.is_empty() {
		vec![
			".com".to_string(),
			".exe".to_string(),
			".bat".to_string(),
			".cmd".to_string(),
		]
	} else {
		Extensions
	}
}

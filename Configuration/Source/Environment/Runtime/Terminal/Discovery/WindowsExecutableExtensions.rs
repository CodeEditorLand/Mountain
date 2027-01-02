//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::WindowsExecutableExtensions: returns the executable extensions probed on Windows, lower-cased

/// Returns the executable extensions probed on Windows, lower-cased.
pub(crate) fn Fn() -> Vec<String> {
	let Raw = Hosted::Environment::Read::String("PATHEXT")
		.unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string());

	let Extensions: Vec<String> = Raw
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

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

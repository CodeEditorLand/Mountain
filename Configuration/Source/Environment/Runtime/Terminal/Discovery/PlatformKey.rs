//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::PlatformKey: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;
/// Returns the terminal platform key used by the platform-suffixed settings.
pub fn Fn() -> &'static str {
	if cfg!(windows) {
		"windows"
	} else if cfg!(target_os = "macos") {
		"osx"
	} else {
		"linux"
	}
}

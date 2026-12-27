//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::PlatformKey: leaf

/// Returns the terminal platform key used by the platform-suffixed settings.
pub fn Fn() -> &'static str {
	if Hosted::Platform::Is_Windows::Const {
		"windows"
	} else if Hosted::Platform::Is_MacOS::Const {
		"osx"
	} else {
		"linux"
	}
}

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

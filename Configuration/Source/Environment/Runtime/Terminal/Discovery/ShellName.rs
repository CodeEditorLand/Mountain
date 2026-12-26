//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ShellName: leaf

/// Returns the shell binary file name from a full path, or an empty string.
pub(crate) fn Fn(ShellPath:&str) -> &str {

	Path::new(ShellPath).file_name().and_then(|N| N.to_str()).unwrap_or("")
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::dev_log;

//! # LibraryMountain::Environment::Runtime::Terminal::Types::ResolvedProfile: leaf

/// A terminal profile resolved from configuration or platform defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Human-readable profile name (for example `PowerShell` or `bash`).
	pub Name:String,

	/// Executable path or command name used to spawn the shell.
	pub Path:String,

	/// Extra arguments configured for the profile.
	pub Args:Vec<String>,
}

use std::path::{Path, PathBuf};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use crate::dev_log;

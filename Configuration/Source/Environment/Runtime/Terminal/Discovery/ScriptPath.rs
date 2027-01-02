//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ScriptPath: returns the resource-dir path for a named integration script

/// Returns the resource-dir path for a named integration script.
pub(crate) fn Fn(AppHandle: &AppHandle, Name: &str) -> Option<PathBuf> {
	let Base = AppHandle.path().resource_dir().ok()?;

	let Candidate = Base.join("scripts/shell-integration").join(Name);

	if Candidate.exists() {
		Some(Candidate)
	} else {
		dev_log!(
			"terminal",
			"[ShellIntegration] script not found at {} (bundled .app only)",
			Candidate.display()
		);

		None
	}
}

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

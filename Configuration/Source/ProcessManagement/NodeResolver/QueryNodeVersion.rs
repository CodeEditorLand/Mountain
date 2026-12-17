//! # Mountain::ProcessManagement::NodeResolver::QueryNodeVersion
//!
//! ## What this is
//!
//! Runs `node --version` on the resolved binary and returns its reported
//! version string (e.g. `v24.8.0`); no timeout because `--version` never
//! blocks.
//!
//! ## What it refuses
//!
//! - Spawn failure (misconfigured PATH), non-zero exit or empty output:
//!   returns `None`.

use std::path::Path;

/// Public entry point for this module.
pub fn Fn(NodePath:&Path) -> Option<String> {
	let Output =
		std::process::Command::new(NodePath).arg("--version").output().ok()?;

	if !Output.status.success() {
		return None;
	}

	let Reported = String::from_utf8(Output.stdout).ok()?.trim().to_string();

	if Reported.is_empty() { None } else { Some(Reported) }
}

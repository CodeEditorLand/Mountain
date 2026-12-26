//! # LibraryMountain::ProcessManagement::NodeResolver::Support::QueryNodeVersion: Node version probe
//!
//! ## Contract
//!
//! - `Fn(<NodePath>) -> Option<String>`: runs `<NodePath> --version` and
//!   returns the trimmed stdout when the command succeeds and output is
//!   non-empty UTF-8.
//! - Refuses spawn failure, non-zero exit, non-UTF-8 stdout or empty output by
//!   returning `None` (mechanism: `Option`/`?` and `match`).
//!
//! ## Limits
//!
//! - Does not impose a timeout; it assumes `--version` returns promptly.
//! - Does not validate the reported version format.

/// Returns the version reported by `NodePath --version`, or `None` on failure.
pub fn Fn(NodePath:&Path) -> Option<String> {

	let Output = crate::ProcessManagement::HiddenCommand::Std(NodePath)
		.arg("--version")
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Reported = String::from_utf8(Output.stdout).ok()?.trim().to_string();

	if Reported.is_empty() { None } else { Some(Reported) }
}

use std::path::Path;

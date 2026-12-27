//! # LibraryMountain::ProcessManagement::NodeResolver::Support::QueryNodeVersion: Node version probe
//!
//! ## Contract
//!
//! - `Fn(<NodePath>) -> Option<String>`: runs `<NodePath> --version` and
//!   returns the trimmed stdout when the command succeeds and output is
//!   non-empty UTF-8.
//! - Refuses spawn failure, non-zero exit, non-UTF-8 stdout or empty output by
//!   returning `None` (mechanism: `Option`/`?` and `match`).
//! - Caches the answer per `NodePath` for the process lifetime: the workbench
//!   asks for `ISandboxConfiguration` several times during startup, and each
//!   request must not spawn another `node --version` child.
//!
//! ## Limits
//!
//! - Does not impose a timeout; it assumes `--version` returns promptly.
//! - Does not validate the reported version format.
//! - An in-place Node upgrade at the same path is not observed until Mountain
//!   restarts; `NodeResolver` already pins one binary per process anyway.

/// Returns the version reported by `NodePath --version`, or `None` on failure.
pub fn Fn(NodePath:&Path) -> Option<String> {
	static Versions:OnceLock<Mutex<HashMap<PathBuf, Option<String>>>> =
		OnceLock::new();

	let Cache = || Versions.get_or_init(|| Mutex::new(HashMap::new()));

	let Key = NodePath.to_path_buf();

	if let Ok(Guard) = Cache().lock() {
		if let Some(Cached) = Guard.get(&Key) {
			return Cached.clone();
		}
	}

	let Queried = (|| -> Option<String> {
		let Output = crate::ProcessManagement::HiddenCommand::Std(NodePath)
			.arg("--version")
			.output()
			.ok()?;

		if !Output.status.success() {
			return None;
		}

		let Reported =
			String::from_utf8(Output.stdout).ok()?.trim().to_string();

		if Reported.is_empty() { None } else { Some(Reported) }
	})();

	if let Ok(mut Guard) = Cache().lock() {
		Guard.insert(Key, Queried.clone());
	}

	Queried
}

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

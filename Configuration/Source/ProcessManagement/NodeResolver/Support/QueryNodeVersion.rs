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
pub fn Fn(NodePath: &Path) -> Option<String> {
	// One cell per path: concurrent first callers block on the same
	// `OnceLock::get_or_init` and only one of them spawns `node --version`.
	static Versions: OnceLock<
		Mutex<BBTreeMap<PathBuf, Arc<OnceLock<Option<String>>>>>,
	> = OnceLock::new();

	let Query = || -> Option<String> {
		let Outcome = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New(NodePath)
				.With_Arguments(["--version"]),
			&Hosted::Process::Cancellation::New(),
		)
		.ok()?;

		if !Outcome.Success {
			return None;
		}

		let Reported =
			String::from_utf8(Outcome.Stdout.Bytes).ok()?.trim().to_string();

		if Reported.is_empty() { None } else { Some(Reported) }
	};

	let Key = NodePath.to_path_buf();

	(match Versions.get_or_init(|| Mutex::new(BBTreeMap::new())).lock() {
		Ok(mut Guard) => {
			Arc::clone(
				Guard.entry(Key).or_insert_with(|| Arc::new(OnceLock::new())),
			)
		},

		Err(_) => return Query(),
	})
	.get_or_init(Query)
	.clone()
}

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex, OnceLock},
};

use bbtree::unsync::BBTreeMap;

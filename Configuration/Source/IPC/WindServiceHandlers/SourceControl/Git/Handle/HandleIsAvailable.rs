//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleIsAvailable: probe whether git is usable
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:isAvailable -> bool`; runs `git --version` and caches only `true` in
//!   a `OnceLock`.
//! - Refuses a spawn or non-zero-status failure by returning `false` instead of
//!   an error (mechanism: `map`/`unwrap_or(false)`), and does not cache that
//!   `false`.
//!
//! ## Limits
//!
//! - A transient miss re-runs the probe on the next call; the cache is
//!   per-process and never expires once `true`.
//! - `<Arguments>` is ignored.

/// Probes `git --version` and returns whether it succeeded.
///
/// # Errors
///
/// Never returns `Err`; a failed probe yields `false`.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	// Cache only a `true` result - once git is confirmed available it stays
	// available for the process lifetime.  A `false` result is NOT cached:
	// the first probe may run before EnhanceShellEnvironment has extended
	// PATH, so a transient miss must not permanently disable the SCM UI.
	static Cache: OnceLock<bool> = OnceLock::new();

	if Cache.get() == Some(&true) {
		return Ok(json!(true));
	}

	let Available = Hosted::Process::Run::Await(
		&Hosted::Process::Specification::Specification::New("git")
			.With_Arguments(["--version"]),
		&Hosted::Process::Cancellation::New(),
	)
	.await
	.map(|O| O.Success)
	.unwrap_or(false);

	if Available {
		let _ = Cache.set(true);
	}

	dev_log!("git", "[Git] isAvailable={}", Available);

	Ok(json!(Available))
}

use std::sync::OnceLock;

use serde_json::{Value, json};

use crate::dev_log;

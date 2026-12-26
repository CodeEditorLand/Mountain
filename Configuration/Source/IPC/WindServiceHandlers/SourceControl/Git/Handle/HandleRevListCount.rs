//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleRevListCount: count commits in a range
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:revListCount(repoPath, fromRef, toRef) -> u64`; equivalent to `git
//!   rev-list --count from..to`, feeding the ahead/behind badges in the GitLens
//!   / SCM viewlet.
//! - Refuses an empty `repoPath`, `fromRef` or `toRef` with `"git:revListCount
//!   requires repoPath, fromRef, toRef"` and a non-zero exit with `"git
//!   rev-list failed: <stderr>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Unparseable stdout yields `0` (`unwrap_or(0)`).
//! - The operation id is a fresh random UUID, so the caller cannot cancel this
//!   invocation by id.

/// Counts commits in `<fromRef>..<toRef>` in `<repoPath>`.
///
/// # Errors
///
/// Returns an error string when any argument is empty, when `git` cannot
/// run, or when `git rev-list` exits non-zero.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let RepoPath = ArgString(&Arguments, 0);

	let FromRef = ArgString(&Arguments, 1);

	let ToRef = ArgString(&Arguments, 2);

	if RepoPath.is_empty() || FromRef.is_empty() || ToRef.is_empty() {
		return Err(
			"git:revListCount requires repoPath, fromRef, toRef".to_string()
		);
	}

	let Range = format!("{}..{}", FromRef, ToRef);

	let (ExitCode, Stdout, Stderr) = RunGit(
		&uuid::Uuid::new_v4().to_string(),

		&["rev-list".to_string(), "--count".to_string(), Range],

		Some(&RepoPath),
	)
	.await?;

	if ExitCode != 0 {
		return Err(format!("git rev-list failed: {}", Stderr));
	}

	Ok(json!(Stdout.trim().parse::<u64>().unwrap_or(0)))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

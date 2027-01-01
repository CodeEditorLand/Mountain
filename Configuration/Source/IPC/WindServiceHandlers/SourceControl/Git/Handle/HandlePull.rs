//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandlePull: fast-forward pull
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:pull(operationID, repoPath) -> bool`; reads HEAD, runs `pull
//!   --ff-only` (avoiding surprise merge commits), reads HEAD again and returns
//!   `true` when it moved.
//! - Refuses an empty `repoPath` with `"git:pull requires repoPath"`, a HEAD
//!   read failure before or after the pull, and a non-zero pull exit with error
//!   strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A non-fast-forward pull fails rather than creating a merge commit.
//! - Only movement of HEAD is reported; the handler does not report which
//!   commits arrived.

/// Pulls `--ff-only` in `<repoPath>` and reports whether HEAD moved.
///
/// # Errors
///
/// Returns an error string when `repoPath` is empty, when HEAD cannot be
/// read, when `git` cannot run, or when `git pull` exits non-zero.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let OperationID = ArgString(&Arguments, 0);

	let RepoPath = ArgString(&Arguments, 1);

	if RepoPath.is_empty() {
		return Err("git:pull requires repoPath".to_string());
	}

	let (BeforeExit, Before, _) = RunGit(
		&OperationID,

		&["rev-parse".to_string(), "HEAD".to_string()],

		Some(&RepoPath),
	)
	.await?;

	if BeforeExit != 0 {
		return Err("git:pull: failed to read HEAD before pull".to_string());
	}

	let (PullExit, _, PullStderr) = RunGit(
		&OperationID,

		&["pull".to_string(), "--ff-only".to_string()],

		Some(&RepoPath),
	)
	.await?;

	if PullExit != 0 {
		return Err(format!("git pull failed: {}", PullStderr));
	}

	let (AfterExit, After, _) = RunGit(
		&OperationID,

		&["rev-parse".to_string(), "HEAD".to_string()],

		Some(&RepoPath),
	)
	.await?;

	if AfterExit != 0 {
		return Err("git:pull: failed to read HEAD after pull".to_string());
	}

	Ok(json!(Before.trim() != After.trim()))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

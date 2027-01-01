//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleFetch: fetch the configured upstream
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:fetch(operationID, repoPath)`; runs plain `git fetch` against the
//!   configured upstream (no remote argument, no `--all`).
//! - Refuses an empty `repoPath` with `"git:fetch requires repoPath"` and a
//!   non-zero exit with `"git fetch failed: <stderr>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The handler does not select a remote or refspec and does not prune.
//! - `<stderr>` is interpolated untrimmed.

/// Fetches the configured upstream in `<repoPath>` and returns `null`.
///
/// # Errors
///
/// Returns an error string when `repoPath` is empty, when `git` cannot run,
/// or when `git fetch` exits non-zero.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let OperationID = ArgString(&Arguments, 0);

	let RepoPath = ArgString(&Arguments, 1);

	if RepoPath.is_empty() {
		return Err("git:fetch requires repoPath".to_string());
	}

	let (ExitCode, _, Stderr) =
		RunGit(&OperationID, &["fetch".to_string()], Some(&RepoPath)).await?;

	if ExitCode != 0 {
		return Err(format!("git fetch failed: {}", Stderr));
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Git:HandleFetch",
		),
	)
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

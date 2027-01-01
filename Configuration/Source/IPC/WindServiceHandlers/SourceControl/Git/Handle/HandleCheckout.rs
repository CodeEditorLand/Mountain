//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleCheckout: check out a treeish
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:checkout(operationID, repoPath, treeish, detached?)`; runs `git
//!   checkout` with `--detach` when requested so callers can land on a commit
//!   hash without creating a tracking branch.
//! - Refuses an empty `repoPath` or `treeish` with `"git:checkout requires
//!   repoPath and treeish"` and a non-zero exit with `"git checkout failed:
//!   <stderr>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `<treeish>` is passed without a `--` separator, so a value beginning with
//!   `-` is parsed by git as an option.
//! - `<stderr>` is interpolated untrimmed; the handler does not validate the
//!   treeish beyond git's exit status.

/// Checks out `<treeish>` in `<repoPath>` and returns `null`.
///
/// # Errors
///
/// Returns an error string when `repoPath` or `treeish` is empty, when
/// `git` cannot run, or when `git checkout` exits non-zero.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let OperationID = ArgString(&Arguments, 0);

	let RepoPath = ArgString(&Arguments, 1);

	let Treeish = ArgString(&Arguments, 2);

	let Detached = ArgBool(&Arguments, 3);

	if RepoPath.is_empty() || Treeish.is_empty() {
		return Err("git:checkout requires repoPath and treeish".to_string());
	}

	let Argv: Vec<String> = if Detached {
		vec!["checkout".to_string(), "--detach".to_string(), Treeish]
	} else {
		vec!["checkout".to_string(), Treeish]
	};

	let (ExitCode, _, Stderr) =
		RunGit(&OperationID, &Argv, Some(&RepoPath)).await?;

	if ExitCode != 0 {
		return Err(format!("git checkout failed: {}", Stderr));
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Git:HandleCheckout",
		),
	)
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::{
		ArgBool::Fn as ArgBool,
		ArgString::Fn as ArgString,
	},
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

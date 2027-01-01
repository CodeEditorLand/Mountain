//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandlePush: push a repository
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:push(operationID, repoPath, extraArgs?) -> bool`; runs `git push` in
//!   the repository (extra string arguments appended verbatim, e.g.
//!   `--set-upstream origin HEAD`), registers the spawned PID for `git:cancel`,
//!   and answers `true` when the push exits zero.
//! - Refuses an empty `repoPath` with `"git:push requires repoPath"` and a
//!   non-zero exit with `"git push failed: <stderr>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Extra arguments are not validated; non-string array elements are dropped.
//! - `<stderr>` is interpolated untrimmed.

/// Pushes in `<repoPath>` with optional extra arguments and returns `true`.
///
/// # Errors
///
/// Returns an error string when `repoPath` is empty, when `git` cannot run,
/// or when `git push` exits non-zero.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let OperationID = ArgString(&Arguments, 0);

	let RepoPath = ArgString(&Arguments, 1);

	if RepoPath.is_empty() {
		return Err("git:push requires repoPath".to_string());
	}

	let mut Args: Vec<String> = vec!["push".to_string()];

	if let Some(Value::Array(Extra)) = Arguments.get(2) {
		for Each in Extra {
			if let Some(Text) = Each.as_str() {
				Args.push(Text.to_string());
			}
		}
	}

	let (PushExit, _, PushStderr) =
		RunGit(&OperationID, &Args, Some(&RepoPath)).await?;

	if PushExit != 0 {
		return Err(format!("git push failed: {}", PushStderr));
	}

	Ok(json!(true))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

//! # Mountain::IPC::WindServiceHandlers::Git::HandleFetch
//!
//! ## What this is
//!
//! Wire method `localGit:fetch(operationID, repoPath)`: plain `git fetch`
//! against the configured upstream (no remote argument, no `--all`), mirroring
//! stock VS Code's `LocalGitService.fetch`.
//!
//! ## What it refuses
//!
//! - Empty `repoPath` or non-zero exit: returned as error strings.

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::arg_string,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = arg_string(&Arguments, 0);

	let RepoPath = arg_string(&Arguments, 1);

	if RepoPath.is_empty() {
		return Err("git:fetch requires repoPath".to_string());
	}

	let (ExitCode, _, Stderr) =
		RunGit(&OperationID, &["fetch".to_string()], Some(&RepoPath)).await?;

	if ExitCode != 0 {
		return Err(format!("git fetch failed: {}", Stderr));
	}

	Ok(Value::Null)
}

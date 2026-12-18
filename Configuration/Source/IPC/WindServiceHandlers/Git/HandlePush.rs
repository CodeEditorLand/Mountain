//! # Mountain::IPC::WindServiceHandlers::Git::HandlePush
//!
//! ## What this is
//!
//! Wire method `git:push(operationID, repoPath, extraArgs?) -> bool`: runs
//! `git push` in the repository (extra string arguments appended verbatim,
//! e.g. `--set-upstream origin HEAD`), registers the spawned PID for
//! `git:cancel`, and answers `true` when the push exits zero.
//!
//! ## What it refuses
//!
//! - Empty `repoPath`: `"git:push requires repoPath"`; non-zero push exit:
//!   `"git push failed: <stderr>"`.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::ArgString,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = ArgString(&Arguments, 0);

	let RepoPath = ArgString(&Arguments, 1);

	if RepoPath.is_empty() {
		return Err("git:push requires repoPath".to_string());
	}

	let mut Args:Vec<String> = vec!["push".to_string()];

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

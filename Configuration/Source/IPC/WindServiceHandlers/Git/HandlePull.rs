//! # Mountain::IPC::WindServiceHandlers::Git::HandlePull
//!
//! ## What this is
//!
//! Wire method `localGit:pull(operationID, repoPath) -> bool`: reads HEAD, runs
//! `pull --ff-only` (avoiding surprise merge commits), reads HEAD again and
//! returns `true` when it moved.
//!
//! ## What it refuses
//!
//! - Empty `repoPath`: `"git:pull requires repoPath"`; HEAD read failures and
//!   non-zero pull exit: error strings.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::arg_string,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = arg_string(&Arguments, 0);

	let RepoPath = arg_string(&Arguments, 1);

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

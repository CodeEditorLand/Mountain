//! # Mountain::IPC::WindServiceHandlers::Git::HandleRevListCount
//!
//! ## What this is
//!
//! Wire method `localGit:revListCount(repoPath, fromRef, toRef) -> u64`:
//! equivalent to `git rev-list --count from..to`, feeding the ahead/behind
//! badges in the GitLens / SCM viewlet.
//!
//! ## What it refuses
//!
//! - Empty `repoPath`, `fromRef` or `toRef`: `"git:revListCount requires
//!   repoPath, fromRef, toRef"`; non-zero exit: `"git rev-list failed:
//!   <stderr>"`.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::arg_string,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RepoPath = arg_string(&Arguments, 0);

	let FromRef = arg_string(&Arguments, 1);

	let ToRef = arg_string(&Arguments, 2);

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

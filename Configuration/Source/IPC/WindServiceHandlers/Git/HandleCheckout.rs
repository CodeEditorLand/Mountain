//! # Mountain::IPC::WindServiceHandlers::Git::HandleCheckout
//!
//! ## What this is
//!
//! Wire method `localGit:checkout(operationID, repoPath, treeish, detached?)`:
//! runs `git checkout` with `--detach` when requested so callers can land on a
//! commit hash without creating a tracking branch.
//!
//! ## What it refuses
//!
//! - Empty `repoPath` or `treeish`: `"git:checkout requires repoPath and
//!   treeish"`; non-zero exit: `"git checkout failed: <stderr>"`.

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::{arg_bool, arg_string},
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let OperationID = arg_string(&Arguments, 0);

	let RepoPath = arg_string(&Arguments, 1);

	let Treeish = arg_string(&Arguments, 2);

	let Detached = arg_bool(&Arguments, 3);

	if RepoPath.is_empty() || Treeish.is_empty() {
		return Err("git:checkout requires repoPath and treeish".to_string());
	}

	let Argv:Vec<String> = if Detached {
		vec!["checkout".to_string(), "--detach".to_string(), Treeish]
	} else {
		vec!["checkout".to_string(), Treeish]
	};

	let (ExitCode, _, Stderr) =
		RunGit(&OperationID, &Argv, Some(&RepoPath)).await?;

	if ExitCode != 0 {
		return Err(format!("git checkout failed: {}", Stderr));
	}

	Ok(Value::Null)
}

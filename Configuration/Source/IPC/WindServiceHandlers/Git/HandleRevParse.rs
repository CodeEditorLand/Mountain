//! # Mountain::IPC::WindServiceHandlers::Git::HandleRevParse
//!
//! ## What this is
//!
//! Wire method `localGit:revParse(repoPath, ref) -> string`: `git rev-parse`
//! with `ref` defaulting to `HEAD`; the output is trimmed because the trailing
//! newline breaks JS-side string equality.
//!
//! ## What it refuses
//!
//! - Empty `repoPath`: `"git:revParse requires repoPath"`; non-zero exit: `"git
//!   rev-parse failed: <stderr>"`.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::{arg_string, arg_string_or},
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let RepoPath = arg_string(&Arguments, 0);

	let Reference = arg_string_or(&Arguments, 1, "HEAD");

	if RepoPath.is_empty() {
		return Err("git:revParse requires repoPath".to_string());
	}

	let (ExitCode, Stdout, Stderr) = RunGit(
		&uuid::Uuid::new_v4().to_string(),
		&["rev-parse".to_string(), Reference],
		Some(&RepoPath),
	)
	.await?;

	if ExitCode != 0 {
		return Err(format!("git rev-parse failed: {}", Stderr));
	}

	Ok(json!(Stdout.trim()))
}

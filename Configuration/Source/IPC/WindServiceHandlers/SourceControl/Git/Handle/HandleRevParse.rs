//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleRevParse: resolve a ref to a hash
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:revParse(repoPath, ref) -> string`; runs `git rev-parse` with `ref`
//!   defaulting to `HEAD`; the output is trimmed because the trailing newline
//!   breaks JS-side string equality.
//! - Refuses an empty `repoPath` with `"git:revParse requires repoPath"` and a
//!   non-zero exit with `"git rev-parse failed: <stderr>"` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The operation id is a fresh random UUID, so the caller cannot cancel this
//!   invocation by id.
//! - Only surrounding whitespace is trimmed; the handler does not validate that
//!   the output is a full object hash.

/// Resolves `<ref>` (default `HEAD`) in `<repoPath>` to trimmed stdout.
///
/// # Errors
///
/// Returns an error string when `repoPath` is empty, when `git` cannot run,
/// or when `git rev-parse` exits non-zero.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let RepoPath = ArgString(&Arguments, 0);

	let Reference = ArgStringOr(&Arguments, 1, "HEAD");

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

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::{
		ArgString::Fn as ArgString,
		ArgStringOr::Fn as ArgStringOr,
	},
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

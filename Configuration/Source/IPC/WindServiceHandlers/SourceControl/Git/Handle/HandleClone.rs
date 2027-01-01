//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleClone: clone a repository
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:clone(operationID, cloneURL, targetPath, ref?)`; runs `git clone`
//!   with `--branch <ref>` when given, followed by `--` and the URL/path so
//!   arguments cannot be read as flags.
//! - Refuses an empty `cloneURL` or `targetPath` with `"git:clone requires
//!   cloneURL and targetPath"` and a non-zero exit with `"git clone failed:
//!   <stderr>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A non-string `ref` argument is treated as absent.
//! - The handler does not create the parent of `<targetPath>` or inspect
//!   `<stderr>` beyond reporting it on failure.

/// Clones `<cloneURL>` into `<targetPath>` and returns `null`.
///
/// # Errors
///
/// Returns an error string when `cloneURL` or `targetPath` is empty, when
/// `git` cannot run, or when `git clone` exits non-zero.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let OperationID = ArgString(&Arguments, 0);

	let CloneURL = ArgString(&Arguments, 1);

	let TargetPath = ArgString(&Arguments, 2);

	if CloneURL.is_empty() || TargetPath.is_empty() {
		return Err("git:clone requires cloneURL and targetPath".to_string());
	}

	let mut Argv: Vec<String> = vec!["clone".to_string()];

	match Arguments.get(3).and_then(Value::as_str).map(str::to_string) {
		Some(Ref) => {
			Argv.push("--branch".to_string());

			Argv.push(Ref);
		},

		None => {},
	}

	Argv.push("--".to_string());

	Argv.push(CloneURL);

	Argv.push(TargetPath);

	let (ExitCode, _, Stderr) = RunGit(&OperationID, &Argv, None).await?;

	if ExitCode != 0 {
		return Err(format!("git clone failed: {}", Stderr));
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Git:HandleClone",
		),
	)
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	SourceControl::Git::Shared::RunGit::Fn::Fn as RunGit,
};

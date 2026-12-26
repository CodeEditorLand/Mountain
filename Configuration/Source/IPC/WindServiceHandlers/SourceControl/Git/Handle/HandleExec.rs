//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleExec: run arbitrary git argv
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: handles wire method
//!   `git:exec`; runs arbitrary `git` argv for commands outside the curated
//!   list; accepts `{Arguments, cwd?, operationId?}` or the legacy `(argv,
//!   cwd?)` shape and returns `{stdout, stderr, exitCode}`.
//! - `MUST` pass a non-empty argv; an empty or unrecognized first argument
//!   returns `"git:exec requires non-empty Arguments"`.
//! - Refuses an empty argv (mechanism: `Result`); a missing `operationId` gets
//!   a fresh UUID.
//!
//! ## Limits
//!
//! - Arbitrary argv is passed to `git` without an allowlist.
//! - The `"localGit:exec arguments must be an object"` error arm is unreachable
//!   because the enclosing guard already checks `is_object`.
//! - Non-string elements in the legacy argv array are dropped by
//!   `AsStringArray`.

/// Runs the requested `git` argv and returns `{stdout, stderr, exitCode}`.
///
/// # Errors
///
/// Returns an error string when the argv is empty or when `git` fails to
/// spawn, wait or finish within the timeout.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let (Argv, Cwd, OperationID) = match Arguments.first() {
		Some(First) if First.is_object() => {
			let Obj = M!(Let_Some(First.as_object(), Obj, {
				return Err(
					"localGit:exec arguments must be an object".to_string()
				);
			}));

			(
				M!(Obj |> Key("Arguments") |> Map(AsStringArray) |> Default),

				M!(Obj |> Key("cwd") |> Texted |> Or("") |> Genic),

				M!(Obj |> Key("operationId") |> Texted |> Or("") |> Genic),
			)
		},

		Some(First) if First.is_array() => {
			(
				AsStringArray(First),

				M!(Arguments
				|> Key(1)
				|> Texted
				|> Map(str::to_string)
				|> Default),

				String::new(),
			)
		},

		_ => (Vec::new(), String::new(), String::new()),
	};

	if Argv.is_empty() {
		return Err("git:exec requires non-empty Arguments".to_string());
	}

	let OperationIDRef = if OperationID.is_empty() {
		uuid::Uuid::new_v4().to_string()
	} else {
		OperationID
	};

	let (ExitCode, Stdout, Stderr) = RunGit(
		&OperationIDRef,

		&Argv,

		if Cwd.is_empty() { None } else { Some(Cwd.as_str()) },
	)
	.await?;

	Ok(json!({
		"exitCode": ExitCode,
		"stderr": Stderr,
		"stdout": Stdout,
	}))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::SourceControl::Git::Shared::{
	AsStringArray::Fn as AsStringArray,
	RunGit::Fn::Fn as RunGit,
};

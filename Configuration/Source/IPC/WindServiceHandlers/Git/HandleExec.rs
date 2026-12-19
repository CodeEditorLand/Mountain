//! # Mountain::IPC::WindServiceHandlers::Git::HandleExec
//!
//! ## What this is
//!
//! Wire method `localGit:exec`: runs arbitrary `git` argv for commands outside
//! the curated list; accepts `{Arguments, cwd?, operationId?}` or the legacy
//! `(argv, cwd?)` shape and returns `{stdout, stderr, exitCode}`.
//!
//! ## What it refuses
//!
//! - Empty arguments: `"git:exec requires non-empty Arguments"`; non-object
//!   modern shape: `"localGit:exec arguments must be an object"`.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Git::Shared::{
	AsStringArray::Fn as AsStringArray,
	RunGit::Fn as RunGit,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let (Argv, Cwd, OperationID) = match Arguments.first() {
		Some(First) if First.is_object() => {
			let Obj = M!(Let_Some(First.as_object(), Obj, {
				return Err(
					"localGit:exec arguments must be an object".to_string()
				);
			}));

			let Argv =
				M!(Obj |> Key("Arguments") |> Map(AsStringArray) |> Default);

			let Cwd = M!(Obj |> Key("cwd") |> Texted |> Or("") |> Genic);

			let OperationID =
				M!(Obj |> Key("operationId") |> Texted |> Or("") |> Genic);

			(Argv, Cwd, OperationID)
		},

		Some(First) if First.is_array() => {
			let Argv = AsStringArray(First);

			let Cwd = M!(Arguments
				|> Key(1)
				|> Texted
				|> Map(str::to_string)
				|> Default);

			(Argv, Cwd, String::new())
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

	let CwdOpt = if Cwd.is_empty() { None } else { Some(Cwd.as_str()) };

	let (ExitCode, Stdout, Stderr) =
		RunGit(&OperationIDRef, &Argv, CwdOpt).await?;

	Ok(json!({
		"exitCode": ExitCode,
		"stderr": Stderr,
		"stdout": Stdout,
	}))
}

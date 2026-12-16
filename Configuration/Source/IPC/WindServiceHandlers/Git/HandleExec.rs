//! `localGit:exec` - arbitrary `git` argv. Used by the Git
//! extension for commands not on the curated `clone/pull/...`
//! list. Accepts both the modern `{ Arguments, cwd?,
//! operationID? }` shape and the legacy positional
//! `(argv: string[], cwd?: string)`.

use FactoryMacro::T;
use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Git::Shared::{
	AsStringArray::Fn as AsStringArray,
	RunGit::Fn as RunGit,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let (Argv, Cwd, OperationID) = match Arguments.first() {
		Some(First) if First.is_object() => {
			let Obj = First.as_object().unwrap();

			let Argv =
				T!(Obj.get("Arguments").map(AsStringArray) |> Default);

			let Cwd = Obj
				.get("cwd")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let OperationID = Obj
				.get("operationId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			(Argv, Cwd, OperationID)
		},

		Some(First) if First.is_array() => {
			let Argv = AsStringArray(First);

			let Cwd = T!(Arguments
				.get(1)
				.and_then(::serde_json::Value::as_str)
				.map(str::to_string)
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
		"stdout": Stdout,
		"stderr": Stderr,
		"exitCode": ExitCode,
	}))
}

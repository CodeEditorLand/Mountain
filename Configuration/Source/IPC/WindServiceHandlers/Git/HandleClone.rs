//! # Mountain::IPC::WindServiceHandlers::Git::HandleClone
//!
//! ## What this is
//!
//! Wire method `localGit:clone(operationID, cloneUrl, targetPath, ref?)`:
//! runs `git clone` with `--branch <ref>` when given, followed by `--` and the
//! URL/path so arguments cannot be read as flags.
//!
//! ## What it refuses
//!
//! - Empty `cloneUrl` or `targetPath`: `"git:clone requires cloneUrl and
//!   targetPath"`; non-zero exit: `"git clone failed: <stderr>"`.

use serde_json::Value;

use crate::IPC::WindServiceHandlers::{
	Git::Shared::RunGit::Fn as RunGit,
	Utilities::JSONValueHelpers::arg_string,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = arg_string(&Arguments, 0);

	let CloneURL = arg_string(&Arguments, 1);

	let TargetPath = arg_string(&Arguments, 2);

	let Reference =
		Arguments.get(3).and_then(Value::as_str).map(str::to_string);

	if CloneURL.is_empty() || TargetPath.is_empty() {
		return Err("git:clone requires cloneUrl and targetPath".to_string());
	}

	let mut Argv:Vec<String> = vec!["clone".to_string()];

	match Reference {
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

	Ok(Value::Null)
}

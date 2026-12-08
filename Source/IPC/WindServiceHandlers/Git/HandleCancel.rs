//! `localGit:cancel(operationID)` - SIGTERM (Unix) or
//! `taskkill /T /F` (Windows) the pid stashed for
//! `OperationID`. Silent no-op when the id is unknown so
//! late-arriving cancels for already-finished operations
//! don't spam errors.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		Git::Shared::TakePid::Fn as TakePid,
		Utilities::JSONValueHelpers::arg_string,
	},
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = arg_string(&Arguments, 0);

	match TakePid(&OperationID) {
		Some(Pid) => {
			dev_log!("git", "[Git] cancel op={} pid={}", OperationID, Pid);

			#[cfg(unix)]
			{
				let _ = std::process::Command::new("kill")
					.args(["-TERM", &Pid.to_string()])
					.output();
			}

			#[cfg(windows)]
			{
				let _ = std::process::Command::new("taskkill")
					.args(["/PID", &Pid.to_string(), "/T", "/F"])
					.output();
			}
		},

		None => {
			dev_log!("git", "[Git] cancel op={} pid=<unknown>", OperationID);
		},
	}

	Ok(Value::Null)
}

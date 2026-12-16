//! `localGit:cancel(operationID)` - SIGTERM (Unix) or
//! `taskkill /T /F` (Windows) the pid stashed for
//! `OperationID`. Silent no-op when the id is unknown so
//! late-arriving cancels for already-finished operations
//! don't spam errors.

use FactoryMacro::T;
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Git::Shared::TakePID::Fn as TakePID,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = T!(Arguments
		.get(0)
		.and_then(::serde_json::Value::as_str)
		.map(str::to_string)
		|> Default);

	match TakePID(&OperationID) {
		Some(PID) => {
			dev_log!("git", "[Git] cancel op={} pid={}", OperationID, PID);

			#[cfg(unix)]
			{
				let _ = std::process::Command::new("kill")
					.args(["-TERM", &PID.to_string()])
					.output();
			}

			#[cfg(windows)]
			{
				let _ = std::process::Command::new("taskkill")
					.args(["/PID", &PID.to_string(), "/T", "/F"])
					.output();
			}
		},

		None => {
			dev_log!("git", "[Git] cancel op={} pid=<unknown>", OperationID);
		},
	}

	Ok(Value::Null)
}

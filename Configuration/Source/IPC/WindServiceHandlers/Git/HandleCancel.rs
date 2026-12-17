//! # Mountain::IPC::WindServiceHandlers::Git::HandleCancel
//!
//! ## What this is
//!
//! Wire method `localGit:cancel(operationID)`: sends SIGTERM (Unix) or
//! `taskkill /T /F` (Windows) to the PID stashed for the operation.
//!
//! ## What it refuses
//!
//! - An unknown id: silent no-op so late cancels for finished operations do not
//!   spam errors.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Git::Shared::TakePID::Fn as TakePID,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let OperationID = M!(Arguments
		.get(0)
		.and_then(|V| V.as_str())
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

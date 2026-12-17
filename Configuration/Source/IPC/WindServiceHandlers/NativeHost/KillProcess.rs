//! # Mountain::IPC::WindServiceHandlers::NativeHost::KillProcess
//!
//! ## What this is
//!
//! Wire method `nativeHost:killProcess`: sends SIGKILL (Unix) or
//! `taskkill /F /PID` (Windows) to a child process, used by VS Code to stop
//! language servers and debug adapters that ignore graceful shutdown.
//!
//! ## What it refuses
//!
//! - A missing or zero PID: returns `null` without spawning anything; spawn
//!   failures are ignored.

use serde_json::Value;

use crate::dev_log;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let PID =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(0)

			as u32;

	if PID == 0 {
		return Ok(Value::Null);
	}

	dev_log!("process", "nativeHost:killProcess pid={}", PID);

	#[cfg(unix)]
	{
		use std::process::Command;

		let _ = Command::new("kill").args(["-9", &PID.to_string()]).status();
	}

	#[cfg(windows)]
	{
		use std::process::Command;

		let _ = Command::new("taskkill")
			.args(["/F", "/PID", &PID.to_string()])
			.status();
	}

	Ok(Value::Null)
}

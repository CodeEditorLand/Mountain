//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::CWD_Of::Fn: CWD_Of

/// The live working directory of `PID` via `lsof`, falling back to `Fallback`
/// when `lsof` cannot answer.
pub(super) fn Fn(PID:u32, Fallback:&str) -> String {

	#[cfg(unix)]
	{
		if let Ok(Output) = crate::ProcessManagement::HiddenCommand::Std("lsof")
			.args(["-a", "-p", &PID.to_string(), "-d", "cwd", "-Fn"])
			.output()

		{
			let Text = String::from_utf8_lossy(&Output.stdout);

			for Line in Text.lines() {
				if let Some(Path) = Line.strip_prefix('n') {
					if !Path.is_empty() {
						return Path.to_string();
					}
				}
			}
		}
	}

	let _ = PID;

	Fallback.to_string()
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

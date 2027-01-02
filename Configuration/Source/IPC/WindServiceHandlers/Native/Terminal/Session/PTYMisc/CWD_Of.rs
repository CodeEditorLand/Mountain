//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::CWD_Of::Fn: CWD_Of
//!
//! ## Contract
//!
//! - `Fn(PID, Fallback) -> String`: returns the live working directory of
//!   `PID`. On Linux/macOS it first asks
//!   `Hosted::Platform::Process::Native::Working_Directory::Fn(PID)`; when that
//!   returns `None`, Unix falls back to `lsof -a -p PID -d cwd -Fn` through
//!   `Hosted::Process::Run::Block` and returns its first non-empty `n` line.
//!   When both probes fail (or on non-Unix targets) it returns `Fallback`.
//!
//! ## Limits
//!
//! - Windows and unsupported Unix targets return `Fallback` unchanged (owner
//!   gap: `Working_Directory` answers on Linux and macOS only; this consumer
//!   keeps no Windows cwd probe); `lsof` remains a Unix fallback for processes
//!   the owner cannot read.

/// The live working directory of `PID` via the shared owner or `lsof`, falling
/// back to `Fallback` when neither can answer.
pub(super) fn Fn(PID: u32, Fallback: &str) -> String {
	#[cfg(unix)]
	{
		if let Some(Path) =
			Hosted::Platform::Process::Native::Working_Directory::Fn(PID)
		{
			return Path;
		}

		if let Ok(Output) = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("lsof").With_Arguments([
				String::from("-a"),
				String::from("-p"),
				PID.to_string(),
				String::from("-d"),
				String::from("cwd"),
				String::from("-Fn"),
			]),
			&Hosted::Process::Cancellation::New(),
		) {
			let Text = Output.Stdout.Text();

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

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

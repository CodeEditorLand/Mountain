//! # Mountain::IPC::WindServiceHandlers::PlatformOpener: shared OS URI opener
//!
//! ## Contract
//!
//! - `Open_Detached(Uri) -> Result<(), String>`: spawns the platform opener
//!   without waiting (`open` on macOS, `cmd /C start "" <uri>` on Windows,
//!   `xdg-open` elsewhere); `Err` carries the spawn error.
//! - `Open_And_Wait(Uri) -> Result<(), String>`: runs the platform opener and
//!   checks its exit status: macOS `open`, Windows `cmd /c start`, Linux tries
//!   `xdg-open`, `gnome-open`, `kde-open`, `x-www-browser` in order. Error
//!   messages: `Failed to execute open command: <err>`, `Failed to open URL:
//!   <stderr>`, `Failed to execute start command: <err>`,
//!   `Failed to open URL with any handler: <err>`.
//! - `MUST NOT` validate schemes: callers refuse `file://` and empty URIs.
//!
//! ## Limits
//!
//! - `Open_Detached` never learns whether the handler succeeded after spawn.
//! - `Open_And_Wait` on Linux stops at the first handler that exits zero and
//!   otherwise reports the last spawn error (a handler that spawns but exits
//!   non-zero does not update the error).

use crate::dev_log;

/// Spawns the platform opener for `Uri` without waiting for exit status.
pub fn Open_Detached(Uri:&str) -> Result<(), String> {
	let Spawn = if cfg!(target_os = "macos") {
		std::process::Command::new("open").arg(Uri).spawn()
	} else if cfg!(target_os = "windows") {
		std::process::Command::new("cmd")
			.args(["/C", "start", "", Uri])
			.spawn()
	} else {
		std::process::Command::new("xdg-open").arg(Uri).spawn()
	};

	match Spawn {
		Ok(_) => Ok(()),

		Err(Error) => Err(format!("Failed to execute open command: {}", Error)),
	}
}

/// Opens `Uri` with the platform opener and checks the exit status.
pub fn Open_And_Wait(Uri:&str) -> Result<(), String> {
	#[cfg(target_os = "macos")]
	{
		let result = std::process::Command::new("open")
			.arg(Uri)
			.output()
			.map_err(|Error| {
				format!("Failed to execute open command: {}", Error)
			})?;

		if !result.status.success() {
			return Err(format!(
				"Failed to open URL: {}",
				String::from_utf8_lossy(&result.stderr)
			));
		}
	}

	#[cfg(target_os = "windows")]
	{
		let result = std::process::Command::new("cmd")
			.args(["/c", "start", Uri])
			.output()
			.map_err(|Error| {
				format!("Failed to execute start command: {}", Error)
			})?;

		if !result.status.success() {
			return Err(format!(
				"Failed to open URL: {}",
				String::from_utf8_lossy(&result.stderr)
			));
		}
	}

	#[cfg(target_os = "linux")]
	{
		let handlers = ["xdg-open", "gnome-open", "kde-open", "x-www-browser"];

		let mut last_error = String::new();

		let mut opened = false;

		for handler in handlers.iter() {
			match std::process::Command::new(handler).arg(Uri).output() {
				Ok(output) if output.status.success() => {
					dev_log!("lifecycle", "opened with {}", handler);

					opened = true;

					break;
				},

				Err(Error) => {
					last_error = Error.to_string();
				},

				_ => {},
			}
		}

		if !opened && !last_error.is_empty() {
			return Err(format!(
				"Failed to open URL with any handler: {}",
				last_error
			));
		}
	}

	Ok(())
}

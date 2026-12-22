//! # LibraryMountain::IPC::WindServiceHandlers::Terminal::LocalPTYGetDefaultShell: default shell path
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns the default shell path as a JSON
//!   string.
//! - `MUST` prefer `$SHELL` on Unix, then the shared
//!   `Common::Probe::Terminal::UnixFallbackShells` order, then
//!   `UnixShellFallback`.
//! - `MUST` prefer installed PowerShell 7 on Windows, then stock Windows
//!   PowerShell; the paths come from the shared `Common::Probe::Terminal`
//!   Windows profile rows.
//!
//! ## Limits
//!
//! - Does not verify that `$SHELL` exists or is executable.
//! - On Windows only checks PowerShell 7's presence; stock PowerShell is
//!   returned without a file check.
//! - Never returns `Err`.

use serde_json::{Value, json};

use Common::Probe::Terminal;

/// Returns the default shell path for the current platform.
pub async fn Fn() -> Result<Value, String> {

	#[cfg(unix)]
	{
		Ok(json!(std::env::var(Terminal::ShellVariable).unwrap_or_else(|_| {
			for Path in Terminal::UnixFallbackShells {
				if std::path::Path::new(Path).exists() {
					return Path.to_string();
				}
			}

			Terminal::UnixShellFallback.to_string()
		})))
	}

	#[cfg(target_os = "windows")]
	{
		let PwshPath =
			Terminal::WindowsPathWithFallback(&Terminal::PowerShell7Row, "");

		if std::path::Path::new(&PwshPath).exists() {
			return Ok(json!(PwshPath));
		}

		Ok(json!(Terminal::WindowsPath(&Terminal::PowerShellRow)))
	}

	#[cfg(not(any(unix, target_os = "windows")))]
	{
		Ok(json!(Terminal::UnixShellFallback))
	}
}

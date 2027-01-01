//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetDefaultShell: default shell path
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns the default shell path as a JSON
//!   string.
//! - `MUST` prefer `$SHELL` on Unix, then the shared
//!   `Common::Probe::Terminal::Unix::UnixFallbackShells::Const` order, then
//!   `Unix::UnixShellFallback::Const`.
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

/// Returns the default shell path for the current platform.
pub async fn Fn() -> Result<Value, String> {

	#[cfg(unix)]
	{
		Ok(json!(
			Hosted::Environment::Read::String(
				Terminal::Command::ShellVariable::Const
			)
			.unwrap_or_else(|| {
				for Path in Terminal::Unix::UnixFallbackShells::Const {
					if std::path::Path::new(Path).exists() {
						return Path.to_string();
					}
				}

				Terminal::Unix::UnixShellFallback::Const.to_string()
			})
		))
	}

	#[cfg(target_os = "windows")]
	{
		let PwshPath = Terminal::WindowsPath::WindowsPathWithFallback::Fn(
			&Terminal::WindowsRows::PowerShell7Row::Const,

			"",
		);

		if std::path::Path::new(&PwshPath).exists() {
			return Ok(json!(PwshPath));
		}

		Ok(json!(Terminal::WindowsPath::WindowsPath::Fn(
			&Terminal::WindowsRows::PowerShellRow::Const
		)))
	}

	#[cfg(not(any(unix, target_os = "windows")))]
	{
		Ok(json!(Terminal::Unix::UnixShellFallback::Const))
	}
}

use serde_json::{Value, json};

use Common::Probe::Terminal;

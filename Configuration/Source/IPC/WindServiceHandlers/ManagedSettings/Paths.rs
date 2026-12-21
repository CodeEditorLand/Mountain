//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::Paths: managed-settings file location and size cap
//!
//! ## Contract
//!
//! - `ManagedFile() -> PathBuf`: returns the platform's well-known
//!   `managed-settings.json` path (macOS `/Library/Application
//!   Support/GitHubCopilot/managed-settings.json`, Linux
//!   `/etc/github-copilot/managed-settings.json`, Windows
//!   `%ProgramFiles%\GitHubCopilot\managed-settings.json`).
//! - `MaxSize: u64`: upper bound (1 MiB) on the size of the file read into the
//!   process.
//!
//! ## Limits
//!
//! - Does not read or check the file; `FileGetRaw` enforces `MaxSize` and
//!   treats an oversized file as absent.
//! - Platforms other than macOS, Linux and Windows fall back to the Linux path.

use std::path::PathBuf;

/// Upper bound on the size of `managed-settings.json` read into the process.
pub const MaxSize:u64 = 1024 * 1024;

/// The managed-settings file name.
const ManagedFileName:&str = "managed-settings.json";

/// The macOS managed-settings directory.
const MacDirectory:&str = "/Library/Application Support/GitHubCopilot";

/// The Linux managed-settings directory.
const LinuxDirectory:&str = "/etc/github-copilot";

/// The Windows vendor directory name.
const WindowsVendor:&str = "GitHubCopilot";

/// The Windows `ProgramFiles` fallback.
const WindowsProgramFiles:&str = "C:\\Program Files";

/// The platform's well-known managed-settings file path.
pub fn ManagedFile() -> PathBuf {
	#[cfg(target_os = "macos")]
	{
		PathBuf::from(MacDirectory).join(ManagedFileName)
	}

	#[cfg(target_os = "linux")]
	{
		PathBuf::from(LinuxDirectory).join(ManagedFileName)
	}

	#[cfg(target_os = "windows")]
	{
		std::env::var_os("ProgramFiles")
			.map(PathBuf::from)
			.unwrap_or_else(|| PathBuf::from(WindowsProgramFiles))
			.join(WindowsVendor)
			.join(ManagedFileName)
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "linux",
		target_os = "windows"
	)))]
	{
		PathBuf::from(LinuxDirectory).join(ManagedFileName)
	}
}

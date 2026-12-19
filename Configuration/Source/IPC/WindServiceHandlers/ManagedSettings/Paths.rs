//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::Paths
//!
//! ## What this is
//!
//! Well-known locations of `managed-settings.json`, mirroring the pinned
//! VS Code desktop constants: macOS
//! `/Library/Application Support/GitHubCopilot/managed-settings.json`, Linux
//! `/etc/github-copilot/managed-settings.json`, Windows
//! `%ProgramFiles%\GitHubCopilot\managed-settings.json`. `ManagedFile` returns
//! the platform path; `MaxSize` is the 1 MB read cap the workbench applies.
//!
//! ## What it refuses
//!
//! - A file larger than `MaxSize`: the reader treats it as absent rather than
//!   loading a hostile or malformed file into memory.

use std::path::PathBuf;

/// Upper bound on the size of `managed-settings.json` read into the process.
pub const MaxSize:u64 = 1024 * 1024;

/// The platform's well-known managed-settings file path.
pub fn ManagedFile() -> PathBuf {
	#[cfg(target_os = "macos")]
	{
		PathBuf::from(
			"/Library/Application Support/GitHubCopilot/managed-settings.json",
		)
	}

	#[cfg(target_os = "linux")]
	{
		PathBuf::from("/etc/github-copilot/managed-settings.json")
	}

	#[cfg(target_os = "windows")]
	{
		let Base = std::env::var_os("ProgramFiles")
			.map(PathBuf::from)
			.unwrap_or_else(|| PathBuf::from("C:\\Program Files"));

		Base.join("GitHubCopilot").join("managed-settings.json")
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "linux",
		target_os = "windows"
	)))]
	{
		PathBuf::from("/etc/github-copilot/managed-settings.json")
	}
}

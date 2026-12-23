//! # LibraryMountain::IPC::WindServiceHandlers::ManagedSettings::Paths: managed-settings file location and size cap
//!
//! ## Contract
//!
//! - `ManagedFile() -> PathBuf`: returns the platform's well-known
//!   `managed-settings.json` path from the generated `Constants` module
//!   (`ManagedSettingsMacOS`, `ManagedSettingsLinux`,
//!   `ManagedSettingsWindowsVendor` + `ManagedSettingsFileName` under
//!   `%ProgramFiles%`, with `Common::Probe::Root::WindowsProgramFiles` as the
//!   fallback).
//! - `MaxSize: u64`: upper bound (1 MiB) on the size of the file read into the
//!   process.
//!
//! ## Limits
//!
//! - Does not read or check the file; `FileGetRaw` enforces `MaxSize` and
//!   treats an oversized file as absent.
//! - Platforms other than macOS, Linux and Windows fall back to the Linux path.
//!
//! Because: the managed-settings locations are upstream knowledge reflected
//! into `Generated/Rest/Constants.rs`; this consumer holds no path literal.

use std::path::PathBuf;

/// Upper bound on the size of `managed-settings.json` read into the process.
pub const MaxSize:u64 = 1024 * 1024;

/// The platform's well-known managed-settings file path.
pub fn ManagedFile() -> PathBuf {
	#[cfg(target_os = "macos")]
	{
		PathBuf::from(crate::Constants::ManagedSettingsMacOS)
	}

	#[cfg(target_os = "linux")]
	{
		PathBuf::from(crate::Constants::ManagedSettingsLinux)
	}

	#[cfg(target_os = "windows")]
	{
		std::env::var_os("ProgramFiles")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				PathBuf::from(Common::Probe::Root::WindowsProgramFiles)
			})
			.join(crate::Constants::ManagedSettingsWindowsVendor)
			.join(crate::Constants::ManagedSettingsFileName)
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "linux",
		target_os = "windows"
	)))]
	{
		PathBuf::from(crate::Constants::ManagedSettingsLinux)
	}
}

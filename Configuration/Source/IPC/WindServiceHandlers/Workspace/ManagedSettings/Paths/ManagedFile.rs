//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Paths::ManagedFile::Fn: ManagedFile

/// The platform's well-known managed-settings file path.
pub fn Fn() -> PathBuf {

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
		Hosted::Environment::Read::OS("ProgramFiles")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				PathBuf::from(
					Common::Probe::Root::Root::WindowsProgramFiles::Const,
				)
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

use std::path::PathBuf;

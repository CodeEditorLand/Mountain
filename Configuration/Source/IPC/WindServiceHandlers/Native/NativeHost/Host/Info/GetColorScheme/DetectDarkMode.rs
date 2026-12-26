//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetColorScheme::DetectDarkMode: probe the platform dark-mode preference

/// Detects the platform dark-mode preference; runs once per process.
pub(super) fn Fn() -> bool {

	// runs once then cached via OnceLock
	#[cfg(target_os = "macos")]
	{
		crate::ProcessManagement::HiddenCommand::Std("defaults")
			.args(["read", "-g", "AppleInterfaceStyle"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.trim()
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "windows")]
	{
		crate::ProcessManagement::HiddenCommand::Std("reg")
			.args([
				"query",

				"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\\
				 Personalize",
				"/v",

				"AppsUseLightTheme",
			])
			.output()
			.ok()
			.map(|O| {
				let Output = String::from_utf8_lossy(&O.stdout);

				Output.contains("0x0") || Output.contains("REG_DWORD    0")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "linux")]
	{
		if crate::ProcessManagement::HiddenCommand::Std("gsettings")
			.args(["get", "org.gnome.desktop.interface", "color-scheme"])
			.output()
			.ok()
			.map(|O| String::from_utf8_lossy(&O.stdout).contains("dark"))
			.unwrap_or(false)

		{
			return true;
		}

		if crate::ProcessManagement::HiddenCommand::Std("gsettings")
			.args(["get", "org.gnome.desktop.interface", "gtk-theme"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)

		{
			return true;
		}

		if std::env::var("KDE_COLOR_SCHEME")
			.ok()
			.map(|V| V.to_lowercase().contains("dark"))
			.unwrap_or(false)

		{
			return true;
		}

		crate::ProcessManagement::HiddenCommand::Std("xfconf-query")
			.args(["-c", "xsettings", "-p", "/Net/ThemeName"])
			.output()
			.ok()
			.map(|O| {
				String::from_utf8_lossy(&O.stdout)
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)
	}

	#[cfg(not(any(
		target_os = "macos",
		target_os = "windows",
		target_os = "linux"
	)))]
	{
		false
	}
}

//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetColorScheme::DetectDarkMode: probe the platform dark-mode preference

/// Detects the platform dark-mode preference; runs once per process.
pub(super) fn Fn() -> bool {
	// runs once then cached via OnceLock
	#[cfg(target_os = "macos")]
	{
		Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("defaults")
				.With_Arguments(["read", "-g", "AppleInterfaceStyle"]),
			&Hosted::Process::Cancellation::New(),
		)
			.ok()
			.map(|O| {
				O.Stdout
					.Text()
					.trim()
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "windows")]
	{
		Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("reg").With_Arguments([
				"query",
				"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\\
				 Personalize",
				"/v",
				"AppsUseLightTheme",
			]),
			&Hosted::Process::Cancellation::New(),
		)
			.ok()
			.map(|O| {
				let Output = O.Stdout.Text();

				Output.contains("0x0") || Output.contains("REG_DWORD    0")
			})
			.unwrap_or(false)
	}

	#[cfg(target_os = "linux")]
	{
		if Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("gsettings").With_Arguments([
				"get",
				"org.gnome.desktop.interface",
				"color-scheme",
			]),
			&Hosted::Process::Cancellation::New(),
		)
			.ok()
			.map(|O| O.Stdout.Text().contains("dark"))
			.unwrap_or(false)
		{
			return true;
		}

		if Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("gsettings").With_Arguments([
				"get",
				"org.gnome.desktop.interface",
				"gtk-theme",
			]),
			&Hosted::Process::Cancellation::New(),
		)
			.ok()
			.map(|O| {
				O.Stdout
					.Text()
					.to_lowercase()
					.contains("dark")
			})
			.unwrap_or(false)
		{
			return true;
		}

		if Hosted::Environment::Read::String("KDE_COLOR_SCHEME")
			.map(|V| V.to_lowercase().contains("dark"))
			.unwrap_or(false)
		{
			return true;
		}

		Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("xfconf-query")
				.With_Arguments(["-c", "xsettings", "-p", "/Net/ThemeName"]),
			&Hosted::Process::Cancellation::New(),
		)
			.ok()
			.map(|O| {
				O.Stdout
					.Text()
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

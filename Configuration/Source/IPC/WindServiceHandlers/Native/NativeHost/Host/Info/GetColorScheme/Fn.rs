//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetColorScheme::Fn::Fn: OS colour scheme probe

/// Returns the cached dark-mode flag and the current high-contrast flag.
pub async fn Fn() -> Result<Value, String> {
	Ok(
		json!({ "dark": (*DarkModeCache.get_or_init(DetectDarkMode)), "highContrast": ({
		#[cfg(target_os = "windows")]
		{
			Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("reg").With_Arguments([
					"query",

					"HKCU\\Control Panel\\Accessibility\\HighContrast",

					"/v",

					"Flags",
				]),

				&Hosted::Process::Cancellation::New(),
			)
				.ok()
				.map(|O| {
					let Output = O.Stdout.Text();

					Output.contains("0x1") || Output.contains("REG_DWORD    1")
				})
				.unwrap_or(false)
		}

		#[cfg(not(target_os = "windows"))]
		{
			#[cfg(target_os = "linux")]
			{
				Hosted::Process::Run::Block(
					&Hosted::Process::Specification::Specification::New("gsettings")
						.With_Arguments([
						"get",

						"org.gnome.desktop.a11y.interface",

						"high-contrast",
					]),

					&Hosted::Process::Cancellation::New(),
				)
					.ok()
					.map(|O| {
						O.Stdout.Text().trim() == "true"
					})
					.unwrap_or(false)
			}

			#[cfg(not(target_os = "linux"))]
			{
				false
			}
		}
	}) }),
	)
}

use serde_json::{Value, json};

use super::{
	DarkModeCache::Const as DarkModeCache,
	DetectDarkMode::Fn as DetectDarkMode,
};

//! # LibraryMountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Get: read base
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the `Base::Const` value when set; otherwise
//!   `<Root::Resolve($HOME, MacAppSupport)>/Land` on macOS,
//!   `<Root::Resolve($HOME, XdgData)>/Land` on Linux,
//!   `<std::env::temp_dir()>/Land` on Windows, and `<Scratch::Tmp>/Land` when
//!   `HOME` is unset or the target OS has no arm.
//!
//! ## Limits
//!
//! - Does not cache the fallback in `Base::Const`; each call recomputes it.
//! - On Windows the fallback is the platform temp directory (usually
//!   `%TEMP%`), not `/tmp`; `Dirs::Fn` normally installs the real Tauri
//!   app-data directory in `Base::Const` before any handler reads this.

/// Returns the userdata base directory, cached or platform-default.
pub fn Fn() -> String {

	match super::Base::Const.get() {
		Some(Directory) => {
			return Directory.clone();
		},

		None => {},
	}

	// Windows has no `/tmp`; the platform temp root comes from `TEMP`/`TMP`
	// through `std::env::temp_dir()`. The real userdata base is installed in
	// `Base::Const` by `Binary::Main::AppLifecycle::Dirs`; this is only the
	// pre-setup/test fallback.
	if cfg!(target_os = "windows") {
		return std::env::temp_dir()
			.join(Common::Probe::Root::AppName)
			.to_string_lossy()
			.into_owned();
	}

	#[cfg(any(target_os = "macos", target_os = "linux"))]
	{
		match std::env::var(Common::Probe::ToolInstall::HomeEnv) {
			Ok(Home) => {
				let HomePath = std::path::Path::new(&Home);

				#[cfg(target_os = "macos")]
				return Common::Probe::Root::Resolve(
					HomePath,

					Common::Probe::Root::MacAppSupport,
				)
				.join(Common::Probe::Root::AppName)
				.to_string_lossy()
				.into_owned();

				#[cfg(target_os = "linux")]
				return Common::Probe::Root::Resolve(
					HomePath,

					Common::Probe::Root::XdgData,
				)
				.join(Common::Probe::Root::AppName)
				.to_string_lossy()
				.into_owned();
			},

			Err(_) => {},
		}
	}

	format!("{}/{}", Common::Probe::Scratch::Tmp, Common::Probe::Root::AppName)
}

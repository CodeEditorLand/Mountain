//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Get: read base
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the `Base::Const` value when set; otherwise
//!   `<Root::Lookup::Resolve::Fn($HOME,
//!   Root::Root::MacAppSupport::Const)>/Land` on macOS,
//!   `<Root::Lookup::Resolve::Fn($HOME, Root::Root::XdgData::Const)>/Land` on
//!   Linux, `<std::env::temp_dir()>/Land` on Windows, and
//!   `<Scratch::Tmp::Const>/Land` when `HOME` is unset or the target OS has no
//!   arm.
//!
//! ## Limits
//!
//! - Does not cache the fallback in `Base::Const`; each call recomputes it.
//! - On Windows the fallback is the platform temp directory (usually `%TEMP%`),
//!   not `/tmp`; `Dirs::Fn` normally installs the real Tauri app-data directory
//!   in `Base::Const` before any handler reads this.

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
	if Hosted::Platform::Is_Windows::Const {
		return std::env::temp_dir()
			.join(Common::Probe::Root::Root::AppName::Const)
			.to_string_lossy()
			.into_owned();
	}

	#[cfg(any(target_os = "macos", target_os = "linux"))]
	{
		match Hosted::Environment::Read::String(
			Common::Probe::ToolInstall::Environment::HomeEnv::Const,
		) {
			Some(Home) => {
				let HomePath = std::path::Path::new(&Home);

				#[cfg(target_os = "macos")]
				return Common::Probe::Root::Lookup::Resolve::Fn(
					HomePath,

					Common::Probe::Root::Root::MacAppSupport::Const,
				)
				.join(Common::Probe::Root::Root::AppName::Const)
				.to_string_lossy()
				.into_owned();

				#[cfg(target_os = "linux")]
				return Common::Probe::Root::Lookup::Resolve::Fn(
					HomePath,

					Common::Probe::Root::Root::XdgData::Const,
				)
				.join(Common::Probe::Root::Root::AppName::Const)
				.to_string_lossy()
				.into_owned();
			},

			None => {},
		}
	}

	format!(
		"{}/{}",

		Common::Probe::Scratch::Tmp::Const,

		Common::Probe::Root::Root::AppName::Const
	)
}

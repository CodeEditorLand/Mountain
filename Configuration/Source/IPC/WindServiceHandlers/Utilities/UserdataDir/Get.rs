//! # Mountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Get: read base
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the `Base::Const` value when set; otherwise
//!   `<Root::Resolve($HOME, MacAppSupport)>/Land` on macOS,
//!   `<Root::Resolve($HOME, XdgData)>/Land` on Linux, and `<Scratch::Tmp>/Land`
//!   when `HOME` is unset or the target OS has no arm.
//!
//! ## Limits
//!
//! - Does not cache the fallback in `Base::Const`; each call recomputes it.
//! - On a target other than macOS or Linux with `HOME` set, it still returns
//!   `/tmp/Land`.

/// Returns the userdata base directory, cached or platform-default.
pub fn Fn() -> String {
	match super::Base::Const.get() {
		Some(Directory) => {
			return Directory.clone();
		},

		None => {},
	}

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

	format!("{}/{}", Common::Probe::Scratch::Tmp, Common::Probe::Root::AppName)
}

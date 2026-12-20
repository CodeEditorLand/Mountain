//! # Mountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Get: read base
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the `Base::Const` value when set; otherwise
//!   `$HOME/Library/Application Support/Land` on macOS,
//!   `$HOME/.local/share/Land` on Linux, and `/tmp/Land` when `HOME` is unset
//!   or the target OS has no arm.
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

	match std::env::var("HOME") {
		Ok(Home) => {
			#[cfg(target_os = "macos")]
			return format!("{}/Library/Application Support/Land", Home);

			#[cfg(target_os = "linux")]
			return format!("{}/.local/share/Land", Home);
		},

		Err(_) => {},
	}

	"/tmp/Land".to_string()
}

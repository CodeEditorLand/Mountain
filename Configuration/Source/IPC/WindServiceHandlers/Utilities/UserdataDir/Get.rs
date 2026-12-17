//! # Mountain::IPC::WindServiceHandlers::Utilities::UserdataDir::Get
//!
//! ## What this is
//!
//! Returns the userdata base directory: the `OnceLock` value if set, else the
//! platform default under `$HOME` (macOS `Library/Application Support/Land`,
//! Linux `.local/share/Land`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: falls back to `/tmp/Land` when `HOME` is unset or
//!   the OS has no default arm.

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

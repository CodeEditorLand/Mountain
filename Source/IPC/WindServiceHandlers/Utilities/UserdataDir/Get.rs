//! Returns the userdata base directory, falling back to platform defaults.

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

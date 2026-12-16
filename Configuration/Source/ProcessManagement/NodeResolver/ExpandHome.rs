//! Expand a leading `~/` against `$HOME`. Returns the input unchanged if
//! `HOME` is unset or the path doesn't start with `~/`.

use std::path::PathBuf;

/// Public entry point for this module.
pub fn Fn(Raw:&str) -> PathBuf {
	match Raw.strip_prefix("~/") {
		Some(Stripped) => {
			match std::env::var("HOME") {
				Ok(Home) => {
					return PathBuf::from(Home).join(Stripped);
				},

				Err(_) => {},
			}
		},

		None => {},
	}

	PathBuf::from(Raw)
}

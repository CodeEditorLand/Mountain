//! # Mountain::ProcessManagement::NodeResolver::ExpandHome
//!
//! ## What this is
//!
//! Expands a leading `~/` against `$HOME`; the input is returned unchanged
//! when `HOME` is unset or the path does not start with `~/`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure path transformation.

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

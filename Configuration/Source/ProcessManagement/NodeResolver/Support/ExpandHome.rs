//! # LibraryMountain::ProcessManagement::NodeResolver::Support::ExpandHome: home-directory expansion
//!
//! ## Contract
//!
//! - `Fn(<Raw>) -> PathBuf`: replaces a leading `~/` with `$HOME` and joins the
//!   remainder; returns `PathBuf::from(Raw)` unchanged otherwise.
//! - Refuses expansion when `Raw` lacks the `~/` prefix or `HOME` is unset
//!   (mechanism: `match` on `strip_prefix` and
//!   `Hosted::Environment::Typed::ReadHomeDirectory`).
//!
//! ## Limits
//!
//! - Does not expand `~` alone or `~user` prefixes.
//! - Does not normalize the result or verify that the path exists.

/// Expands a leading `~/` against `$HOME`, returning `Raw` unchanged otherwise.
pub fn Fn(Raw: &str) -> PathBuf {
	match Raw.strip_prefix("~/") {
		Some(Stripped) => {
			match Hosted::Environment::Typed::ReadHomeDirectory() {
				Some(Home) => {
					return PathBuf::from(Home).join(Stripped);
				},

				None => {},
			}
		},

		None => {},
	}

	PathBuf::from(Raw)
}

use std::path::PathBuf;

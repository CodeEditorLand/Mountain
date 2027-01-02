//! # LibraryMountain::Binary::Host::Extension::ScanPathConfigure::ExpandUserPath: tilde expansion
//!
//! ## Contract
//!
//! - `Fn(<Raw>) -> PathBuf`: expands a leading `~/` to `$HOME/` when a home
//!   directory is known; absolute and relative paths are returned unchanged.
//!
//! ## Limits
//!
//! - Only a leading `~/` is expanded; no shell-style expansion.

/// Expand a leading `~/` to `$HOME/` for user-provided paths. Environment-var
/// overrides frequently come from operators typing `~/.vscode/extensions`
/// without shell expansion (e.g. in `.env` files, GUI launchers, sidecar
/// manifests). Leaves absolute and relative paths untouched.
pub(super) fn Fn(Raw: &str) -> PathBuf {
	match Raw.strip_prefix("~/") {
		Some(Stripped) => {
			match Hosted::Environment::Home::Platform() {
				Some(Home) => {
					return Home.join(Stripped);
				},

				None => {},
			}
		},

		None => {},
	}

	PathBuf::from(Raw)
}

use std::path::PathBuf;

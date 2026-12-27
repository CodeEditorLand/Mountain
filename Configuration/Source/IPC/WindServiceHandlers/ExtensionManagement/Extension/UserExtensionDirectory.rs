//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory: user extension install directory
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: resolves the user-scope extension install directory:
//!   `$Lodge` (expanding a leading `~/` against `$HOME`) when set, otherwise
//!   `Utilities::Path::FiddeeRoot()/extensions` (`$HOME/.fiddee/extensions`).
//! - `MUST` always return a path, falling back to a relative
//!   `.fiddee/extensions` when no home directory is available.
//!
//! ## Limits
//!
//! - Does not create the directory or check that it exists.
//! - If `$Lodge` starts with `~/` and no home directory is found, the raw value
//!   is returned unexpanded.
//! - Does not validate `$Lodge`; an empty value returns an empty path.

/// Returns the user-scope extension install directory.
pub fn Fn() -> PathBuf {
	match std::env::var("Lodge") {
		Ok(Override) => {
			match Override.strip_prefix("~/") {
				Some(Stripped) => {
					match dirs::home_dir() {
						Some(HomeDirectory) => {
							return HomeDirectory.join(Stripped);
						},

						None => {},
					}
				},

				None => {},
			}

			return PathBuf::from(Override);
		},

		Err(_) => {},
	}

	FiddeeRoot().join("extensions")
}

use std::path::PathBuf;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn as FiddeeRoot;

//! # Mountain::IPC::WindServiceHandlers::Extension::UserExtensionDirectory
//!
//! ## What this is
//!
//! User-scope install destination for VSIX unpacks, matching the user-scope
//! scan path in `Binary/Extension/ScanPathConfigure.rs` so installed extensions
//! are discovered on next boot without a sync step. Resolution honours Atom V1
//! `Lodge`: `$Lodge` (with `~/` expanded against `$HOME`), then
//! `$HOME/.fiddee/extensions` via `Utilities::FiddeeRoot`, then `./extensions`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it always yields a path.

use std::path::PathBuf;

use crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn as FiddeeRoot;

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

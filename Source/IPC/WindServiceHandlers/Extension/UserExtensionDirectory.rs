//! User-scope install destination for VSIX unpacks. Matches the user-scope
//! scan path in `Binary/Extension/ScanPathConfigure.rs` so VSIX-installed
//! extensions are discovered on the next Mountain boot without a sync step.
//!
//! Resolution order (honours Atom V1 `Lodge`):
//!   1. `$Lodge` - explicit per-operator override. Leading `~/` expands against
//!      `$HOME`.
//!   2. `$HOME/.fiddee/extensions` - VS Code-style user-scope default, resolved
//!      through `Utilities::FiddeeRoot`.
//!   3. `./extensions` - fallback when `$HOME` is unavailable.

use std::path::PathBuf;

use crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn as FiddeeRoot;

pub fn Fn() -> PathBuf {
	match std::env::var("Lodge") {
		Ok(Override) => {
			if let Some(Stripped) = Override.strip_prefix("~/") {
				if let Some(HomeDirectory) = dirs::home_dir() {
					return HomeDirectory.join(Stripped);
				}
			}

			return PathBuf::from(Override);
		},

		Err(_) => {},
	}

	FiddeeRoot().join("extensions")
}

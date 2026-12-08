//! # Utilities::FiddeeRoot: the user-scope dotfile root
//!
//! ## What this is
//!
//! `$HOME/.fcd` - the user-scope dotfile root. Holds VS Code-style extensions
//! (`~/.fcd/extensions`), recently-opened workspaces
//! (`~/.fcd/workspaces/RecentlyOpened.json`), per-extension storage
//! (`~/.fcd/extensionStorage`, `~/.fcd/globalStorage`), and the
//! background-daemon log and data trees (`~/.fcd/logs`, `~/.fcd/data`).
//!
//! ## Why it exists
//!
//! Renamed from `~/.land` when the product shipped as FIDDEE, then shortened to
//! `.fcd`; centralised here so a future rename touches a single file. All
//! callers resolve their sub-paths from this atom rather than hard-coding the
//! leaf string.
//!
//! ## What it refuses
//!
//! - A missing home: `dirs::home_dir`, then `HOME`, then `USERPROFILE`, then a
//!   relative leaf, so a caller always gets a usable `PathBuf`.

use std::path::PathBuf;

pub mod Name;

/// Returns `$HOME/.fcd` (or `$USERPROFILE\.fcd` on Windows). Falls back to a
/// relative `.fcd` so callers always get a valid `PathBuf` - matches the
/// previous `$HOME/.land` resolution semantics.
pub fn Fn() -> PathBuf {
	match dirs::home_dir() {
		Some(Home) => {
			return Home.join(Name::Const);
		},

		None => {},
	}

	match std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
		Ok(Home) => {
			return PathBuf::from(Home).join(Name::Const);
		},

		Err(_) => {},
	}

	PathBuf::from(Name::Const)
}

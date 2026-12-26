//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot: dotfile root
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: returns `$HOME/.fcd`, falling back to
//!   `$USERPROFILE/.fcd` and then to the relative path `.fcd`.
//! - `Name::Const: &str` is the single spelling of the leaf `.fcd`; every
//!   user-scope path joins it rather than hard-coding the name.
//!
//! ## Limits
//!
//! - Does not verify the directory exists; it is pure path composition.
//! - Resolution order is `dirs::home_dir()`, then `HOME`, then `USERPROFILE`;
//!   the relative fallback depends on the process working directory.

pub mod Name {
	//! # FiddeeRoot::Name: the dotfile directory name
	//!
	//! ## Contract
	//!
	//! - `Const: &str` is the leaf directory name `.fcd` that every user-scope
	//!   path hangs off.
	//!
	//! ## Limits
	//!
	//! - Nothing at this level: one constant; `Fn` joins it to the home
	//!   directory.

	/// The leaf directory name `.fcd`.
	pub const Const:&str = ".fcd";
}

/// Returns `$HOME/.fcd` (or `$USERPROFILE/.fcd`), falling back to a relative
/// `.fcd` when no home variable resolves.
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

use std::path::PathBuf;

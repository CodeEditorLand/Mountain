//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot: dotfile root
//!
//! ## Contract
//!
//! - `Fn() -> PathBuf`: returns `$HOME/.fiddee`, falling back to
//!   `$USERPROFILE/.fiddee` and then to the relative path `.fiddee`.
//! - `Name::Const: &str` is the single spelling of the leaf `.fiddee`; every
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
	//! - `Const: &str` is the leaf directory name `.fiddee` that every
	//!   user-scope path hangs off.
	//!
	//! ## Limits
	//!
	//! - Nothing at this level: one constant; `Fn` joins it to the home
	//!   directory.

	/// The leaf directory name projected from the generated product identity
	/// through the one path-layout owner.
	pub const Const:&str = Common::Profile::Layout::Home::DataDirectory::Const;
}

/// Returns `$HOME/.fiddee` (or `$USERPROFILE/.fiddee`), falling back to a
/// relative `.fiddee` when no home variable resolves.
pub fn Fn() -> PathBuf {

	match dirs::home_dir() {
		Some(Home) => {
			return Home.join(Name::Const);
		},

		None => {},
	}

	match Hosted::Environment::Read::String("HOME")
		.or_else(|| Hosted::Environment::Read::String("USERPROFILE"))

	{
		Some(Home) => {
			return PathBuf::from(Home).join(Name::Const);
		},

		None => {},
	}

	PathBuf::from(Name::Const)
}

use std::path::PathBuf;

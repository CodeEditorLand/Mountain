//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<Outcome::Enum, String>`: dispatch each
//!   parsed verb to the launch outcome; `None` dispatches the declared default
//!   `Open` verb with no folders and no workspace file.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not resolve the folders or start the editor; the boot path
//!   (`Binary::Main::Entry`) does.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

pub mod Outcome;

/// Dispatch one parsed verb to the launch outcome.
///
/// # Errors
///
/// Never returns an error today; the signature keeps the dispatcher shape.
pub fn Fn(Verb:Option<Enum>) -> Result<Outcome::Enum, String> {

	match Verb {
		None => {
			Ok(Outcome::Enum::Launch {
				Folder:Vec::new(),
				Workspace:None,
				UserDataDir:None,
				ExtensionsDir:None,
				ExtensionDevelopmentPath:None,
				Locale:None,
				DisableExtensions:false,
			})
		},

		Some(Enum::Open {
			Folder,
			Workspace,
			UserDataDir,
			ExtensionsDir,
			ExtensionDevelopmentPath,
			Locale,
			DisableExtensions,
		}) => {
			Ok(Outcome::Enum::Launch {
				Folder,
				Workspace,
				UserDataDir,
				ExtensionsDir,
				ExtensionDevelopmentPath,
				Locale,
				DisableExtensions,
			})
		},
	}
}

use crate::CLI::Verb::Enum;

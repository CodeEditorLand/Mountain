//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because `Observe` needs
//!   `--MountainRoot` and `--Out`.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST NOT` write on a derivation error: the model is derived before the
//!   file is opened (mechanism: `?` before `std::fs::write`).
//! - Refuses a derivation, rendering or IO failure (mechanism: `Result<(),
//!   String>`).
//!
//! ## Limits
//!
//! - Does not create parent directories and does not write atomically.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `RunObserve` is a private helper used by the
//! `Observe` arm alone.

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the observation fails.
pub fn Fn(Verb:Option<CLIVerbEnum>) -> Result<(), String> {

	match Verb {
		Some(CLIVerbEnum::Observe { MountainRoot, Out, EditorRoot }) => {
			crate::CLI::RunObserve::Fn(
				&MountainRoot,

				&Out,

				EditorRoot.as_deref(),
			)
		},

		None => {
			Err(String::from(
				"ObservationMain needs a verb: Observe --MountainRoot <dir> --Out <path>",
			))
		},
	}
}

use crate::CLI::Verb::CLIVerbEnum;

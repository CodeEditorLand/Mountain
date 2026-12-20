//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because `Observe` needs
//!   `--MountainRoot` and `--Out`.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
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
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Observe` is a private helper used by the `Observe`
//! arm alone.

use std::path::Path;

use crate::CLI::Verb::Enum;

/// Derive the Track model and write one observation file.
fn Observe(
	Root:&Path,

	Out:&Path,

	Upstream:Option<&Path>,
) -> Result<(), String> {

	let Model =
		crate::Track::Derive::Fn(Root).map_err(|Each| Each.join("\n"))?;

	let Text = crate::Track::Observation::Fn(Root, &Model, Upstream)
		.map_err(|Cause| format!("observation refused: {Cause}"))?;

	std::fs::write(Out, format!("{Text}\n"))
		.map_err(|Cause| format!("observation write refused: {Cause}"))?;

	println!(
		"{}: {} bindings",

		Out.display(),

		Model.Provider.len() + Model.Delegate.len()
	);

	Ok(())
}

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the observation fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Observe { MountainRoot, Out, EditorRoot }) => {
			Observe(&MountainRoot, &Out, EditorRoot.as_deref())
		},

		None => {
			Err(String::from(
				"ObservationMain needs a verb: Observe --MountainRoot <dir> --Out <path>",
			))
		},
	}
}

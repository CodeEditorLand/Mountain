//! # CLI::RunObserve: the Observe helper
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Out>, <Upstream>) -> Result<(), String>`: derives the Track
//!   model, renders one observation and writes it to `<Out>`.
//! - `MUST NOT` write on a derivation error: the model is derived before the
//!   file is opened (mechanism: `?` before `std::fs::write`).
//!
//! ## Limits
//!
//! - Does not create parent directories and does not write atomically.

/// Derive the Track model and write one observation file.
pub(super) fn Fn(
	Root:&Path,

	Out:&Path,

	Upstream:Option<&Path>,
) -> Result<(), String> {

	let Model = crate::Track::Pipeline::Derive::Fn(Root)
		.map_err(|Each| Each.join("\n"))?;

	let Text =
		crate::Track::Pipeline::Observation::Fn::Fn(Root, &Model, Upstream)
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

use std::path::Path;

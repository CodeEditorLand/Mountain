//! # Protocol::Contract: Mountain's wires against the caller's
//!
//! ## Contract
//!
//! - `Declared(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: reads
//!   Cocoon's `Namespace.ts` and returns quoted `register_*_provider` names.
//! - `Fn(<Root>, <Provider>) -> Result<(Vec<String>, Vec<String>),
//!   Vec<String>>`: returns the Mountain-only wires and the caller-only wires.
//! - `MUST NOT` derive a wire name: the caller's spelling is read from quoted
//!   literals.
//! - Refuses an unreadable declaration file and an empty declaration set with
//!   `Err` naming the source (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Matches only `register_` prefix and `_provider` suffix; other names are
//!   ignored.
//! - Reports the difference only; it does not decide which side is wrong.
//! - Does not verify that a shared wire name means the same behaviour.
//!
//! Because: contract drift is invisible from either file alone.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Track::Provider;

/// The caller's declaration, relative to Mountain's root.
pub const SOURCE:&str =
	"../Cocoon/Source/Services/Handler/VSCodeAPI/Languages/Namespace.ts";

/// The wire names the caller declares.
///
/// # Errors
///
/// Returns a message naming the declaration path when it cannot be read, or
/// when it declares no provider wire.
pub fn Declared(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

	let Path = Root.join(SOURCE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Names:BBTreeSet<String> = Text
		.match_indices('"')
		.filter_map(|(At, _)| {
			let Rest = &Text[At + 1..];

			let End = Rest.find('"')?;

			let Value = &Rest[..End];

			match Value.starts_with("register_") && Value.ends_with("_provider")

			{
				true => Some(Value.to_string()),

				false => None,
			}
		})
		.collect();

	match Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` declares no provider wire")]),

		false => Ok(Names),
	}
}

/// The two sides' difference, by wire name.
///
/// # Errors
///
/// Returns the error from `Declared` when the caller's declaration cannot be
/// read or declares no provider wire.
pub fn Fn(
	Root:&Path,

	Provider:&[Provider::Struct],
) -> Result<(Vec<String>, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Ours:BBTreeSet<String> =
		Provider.iter().map(|Each| Each.Wire.clone()).collect();

	Ok((
		{
			let Eliminated:Vec<String> =
				Ours.difference(&Declared).cloned().collect();

			Eliminated
		},

		{
			let Eliminated:Vec<String> =
				Declared.difference(&Ours).cloned().collect();

			Eliminated
		},
	))
}

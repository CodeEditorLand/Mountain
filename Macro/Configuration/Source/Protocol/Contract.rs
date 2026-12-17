//! # Protocol::Contract: Mountain's wires against the caller's
//!
//! ## What this is
//!
//! The wire names Cocoon's extension-API surface declares, compared with the
//! names Mountain's registration table declares.
//!
//! ## Why it exists
//!
//! An alias is not something to invent from a provider kind: it is whatever the
//! caller actually sends. Cocoon states the names in one table, Mountain states
//! them in another, and the only trustworthy statement about the pair is the
//! difference between the two sets. A name one side declares and the other does
//! not is a contract drift, and it is invisible from either file alone.
//!
//! ## What it refuses
//!
//! - A derived name: the caller's spelling is read, never assembled.
//! - A silent empty answer: a contract file with no wire name is an error.
//! - A claim of equivalence: the result is the difference, not a verdict about
//!   which side is wrong.

use std::{collections::BTreeSet, path::Path};

use crate::Track::Provider;

/// The caller's declaration, relative to Mountain's root.
pub const SOURCE:&str =
	"../Cocoon/Source/Services/Handler/VSCodeAPI/Languages/Namespace.ts";

/// The wire names the caller declares.
pub fn Declared(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Path = Root.join(SOURCE);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let Names:BTreeSet<String> = Text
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
pub fn Fn(
	Root:&Path,

	Provider:&[Provider::Struct],
) -> Result<(Vec<String>, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Ours:BTreeSet<String> =
		Provider.iter().map(|Each| Each.Wire.clone()).collect();

	let MountainOnly:Vec<String> =
		Ours.difference(&Declared).cloned().collect();

	let CallerOnly:Vec<String> = Declared.difference(&Ours).cloned().collect();

	Ok((MountainOnly, CallerOnly))
}

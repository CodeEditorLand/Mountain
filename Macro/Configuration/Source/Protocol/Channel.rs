//! # Protocol::Channel: the channel namespace, beside the Track namespace
//!
//! ## What this is
//!
//! The wire names Common's channel table declares, and which of Mountain's
//! Track operations appear among them.
//!
//! ## Why it exists
//!
//! Mountain dispatches on two surfaces: the IPC channel namespace
//! (`file:stat`) and the Track method namespace (`FileSystem.Stat`,
//! `register_hover_provider`). They are not aliases - a channel names a
//! transport route and a Track method names a handler selection - so a
//! reconciliation that silently matched them would be joining two different
//! protocols. Reporting the two sets, and the intersection, states which names
//! belong to which surface.
//!
//! ## What it refuses
//!
//! - An alias: a name present in both sets is reported as shared, never as a
//!   rename of the other.
//! - A silent empty answer: a channel table with no wire name is an error.
//! - A guess about the IPC surface: this compares Common with Track only,
//!   because Mountain's IPC dispatch is a separate table this reader does not
//!   claim to understand.

use std::{collections::BTreeSet, path::Path};

/// The channel table, relative to Mountain's root.
pub const SOURCE:&str = "../Common/Configuration/Source/IPC/Channel.rs";

/// The wire names the channel table declares.
pub fn Declared(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Path = Root.join(SOURCE);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let At = match Line.find("=> \"") {
			Some(Each) => Each + 4,

			None => continue,
		};

		let Rest = &Line[At..];

		let End = match Rest.find('"') {
			Some(Each) => Each,

			None => continue,
		};

		let Value = &Rest[..End];

		// A channel wire is `namespace:name`; anything else on the right of an
		// arrow is not this table's wire name.
		match Value.contains(':') && !Value.contains(' ') {
			true => {
				Names.insert(Value.to_string());
			},

			false => {},
		}
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` declares no channel")]),

		false => Ok(Names),
	}
}

/// The dispatch table, relative to Mountain's root.
pub const DISPATCH:&str =
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The channel names Mountain's IPC dispatch matches on, read as text.
///
/// This is the candidate set: it sees every quoted `namespace:name` in the
/// file, including strings that are not dispatch arms. `Protocol::Dispatch`
/// reads the arms and is the authority; this remains so the two can be
/// compared.
pub fn Scanned(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Path = Root.join(DISPATCH);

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

			match Value.contains(':')

				&& !Value.contains(' ')

				&& !Value.contains('/')

			{
				true => Some(Value.to_string()),

				false => None,
			}
		})
		.collect();

	match Names.is_empty() {
		true => Err(vec![format!("`{DISPATCH}` matches no channel")]),

		false => Ok(Names),
	}
}

/// The difference between what Common declares and what Mountain dispatches.
pub fn Missing(
	Root:&Path,
) -> Result<(usize, Vec<String>, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Dispatch = crate::Protocol::Dispatch::Fn(Root)?;

	let Dispatched = Dispatch.difference(&Declared).cloned().collect();

	let Undispatched = Declared.difference(&Dispatch).cloned().collect();

	Ok((Declared.len(), Dispatched, Undispatched))
}

/// The channel names one operation set also declares.
pub fn Shared(
	Root:&Path,

	Operation:&[String],
) -> Result<(usize, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Shared:Vec<String> = Operation
		.iter()
		.filter(|Each| Declared.contains(*Each))
		.cloned()
		.collect();

	Ok((Declared.len(), Shared))
}

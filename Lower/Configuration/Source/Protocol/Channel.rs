//! # Protocol::Channel: the channel namespace, beside the Track namespace
//!
//! ## Contract
//!
//! - `Declared(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: reads
//!   Common's channel table and returns each `namespace:name` wire.
//! - `Scanned(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: lexical scan
//!   of quoted `namespace:name` strings in the dispatch file (candidate set).
//! - `Missing(<Root>) -> Result<(usize, Vec<String>, Vec<String>),
//!   Vec<String>>`: returns the declared count, dispatched-not-declared and
//!   declared-not-dispatched using `Protocol::Dispatch::Fn`.
//! - `Shared(<Root>, <Operation>) -> Result<(usize, Vec<String>),
//!   Vec<String>>`: returns the declared count and the operation names present
//!   in the channel table.
//! - `MUST NOT` treat a name present in both sets as an alias of the other.
//! - Refuses an empty channel table or dispatch scan with `Err` naming the
//!   source (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - `Scanned` is a text scan and not authoritative; `Protocol::Dispatch` reads
//!   the match arms, including `Store::Vocabulary::IPC` constant arms resolved
//!   through `Vocabulary.rs`.
//! - Compares Common with Track only; Mountain's IPC dispatch is a separate
//!   table this reader does not claim to understand.
//! - Reports differences only; it does not decide which side is wrong.
//!
//! Because: an IPC channel names a transport route and a Track method names
//! a handler selection; they are different protocols, not aliases.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// The channel table, relative to Mountain's root.
pub const SOURCE:&str = "../Common/Configuration/Source/IPC/Channel.rs";

/// The wire names the channel table declares.
///
/// # Errors
///
/// Returns a message naming the table path when it cannot be read, or when it
/// declares no channel wire.
pub fn Declared(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Path = Root.join(SOURCE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Names:BBTreeSet<String> = BBTreeSet::new();

	for Line in Text.lines() {
		let At = match Line.find("=> \"") {
			Some(Each) => Each + 4,

			None => continue,
		};

		let Rest = &Line[At..];

		let End = M!(Take_Some_Or(Rest.find('"'), Each, continue));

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
///
/// # Errors
///
/// Returns a message naming the dispatch path when it cannot be read, or when
/// no channel-shaped string is found.
pub fn Scanned(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Path = Root.join(DISPATCH);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Names:BBTreeSet<String> = Text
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
///
/// # Errors
///
/// Returns the error from `Declared` or `Protocol::Dispatch::Fn` when either
/// source cannot be read or yields no channel names.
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
///
/// # Errors
///
/// Returns the error from `Declared` when the channel table cannot be read or
/// declares no channel wire.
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

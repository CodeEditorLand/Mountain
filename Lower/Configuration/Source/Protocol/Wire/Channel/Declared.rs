//! # Protocol::Wire::Channel::Declared: the wire names the channel table declares.

/// The wire names the channel table declares.
///
/// # Errors
///
/// Returns a message naming the table path when it cannot be read, or when it
/// declares no channel wire.
pub fn Fn(Root: &Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Path = Root.join(SOURCE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Names: BBTreeSet<String> = BBTreeSet::new();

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

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Source::Const as SOURCE;

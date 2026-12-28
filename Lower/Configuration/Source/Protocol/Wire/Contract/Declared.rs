//! # Protocol::Wire::Contract::Declared: the wire names the caller declares.

/// The wire names the caller declares.
///
/// # Errors
///
/// Returns a message naming the declaration path when it cannot be read, or
/// when it declares no provider wire.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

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

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Source::Const as SOURCE;

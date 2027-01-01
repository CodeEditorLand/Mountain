//! # Protocol::Wire::Channel::Scanned: the channel names Mountain's IPC dispatch matches on.

/// The channel names Mountain's IPC dispatch matches on, read as text.
///
/// This is the candidate set: it sees every quoted `namespace:name` in the
/// file, including strings that are not dispatch arms.
/// `Protocol::Wire::Dispatch` reads the arms and is the authority; this remains
/// so the two can be compared.
///
/// # Errors
///
/// Returns a message naming the dispatch path when it cannot be read, or when
/// no channel-shaped string is found.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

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

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Dispatch::Const as DISPATCH;

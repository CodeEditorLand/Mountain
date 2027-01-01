//! # Protocol::Wire::Event::Declared: the names the registry declares.

/// The names the registry declares.
///
/// # Errors
///
/// Returns a message naming the registry path when it cannot be read, or when
/// it declares no event.
pub fn Fn(Root: &Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Path = Root.join(REGISTRY);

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

		Names.insert(Rest[..End].to_string());
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{REGISTRY}` declares no event")]),

		false => Ok(Names),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Registry::Const as REGISTRY;

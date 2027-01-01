//! # Protocol::Wire::Event::Emitted: the names Mountain emits, read from the calls.

/// The names Mountain emits, read from the calls.
///
/// # Errors
///
/// Returns a message when no emitted event name is found under
/// `Configuration/Source`.
pub fn Fn(Root: &Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Files = crate::Protocol::Source::Feature::Read::Files::Fn(
		&Root.join("Configuration/Source"),
	);

	let mut Names: BBTreeSet<String> = BBTreeSet::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let mut Found = Collector { Names: &mut Names };

		syn::visit::Visit::visit_file(
			&mut Found,
			&M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue)),
		);
	}

	match Names.is_empty() {
		true => Err(vec!["`Source` emits no event".to_string()]),

		false => Ok(Names),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Collector::Struct::EventCollectorRow as Collector;

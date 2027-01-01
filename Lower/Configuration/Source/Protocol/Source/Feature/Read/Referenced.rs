//! # Protocol::Source::Feature::Read::Referenced: the features the source tests.

/// The features the source tests, read from parsed attributes.
pub fn Fn(Root: &Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Base = Root.join(SOURCE);

	let Files = Hosted::Walk::Files::Fn(&Base, Some("rs"));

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
		true => Err(vec![format!("`{SOURCE}` tests no feature")]),

		false => Ok(Names),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use quote::ToTokens;

use super::{
	super::Contract::Source::Const as SOURCE,
	Collector::Struct::ReadCollector as Collector,
};

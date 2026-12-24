//! # Protocol::Source::Feature::Report::UndeclaredAt: every test of an undeclared feature.

/// Every test of an undeclared feature, with its location.
pub fn Fn(Root:&Path) -> Result<Vec<Struct>, Vec<String>> {
	let Declared = Declared(Root)?;

	let Base = Root.join(SOURCE);

	let Files = Hosted::Walk::Files::Fn(&Base, Some("rs"));

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| M!(One |> Lossy).replace('\\', "/"))
			.unwrap_or_else(|_| M!(Each |> Lossy).replace('\\', "/"));

		let mut Found =
			Located { Declared:&Declared, Out:&mut Out, Source:&Relative };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	Ok(Out)
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use super::super::Contract::Source::Const as SOURCE;
use super::super::Contract::Struct::Struct;
use super::super::Read::Declared::Fn as Declared;
use super::super::Read::Located::Struct::Struct as Located;

//! # Protocol::Source::Feature::Report::UndeclaredAt: every test of an undeclared feature.

/// Every test of an undeclared feature, with its location.
pub fn Fn(Root: &Path) -> Result<Vec<FeatureContract>, Vec<String>> {
	let Declared = Declared(Root)?;

	let Base = Root.join(SOURCE);

	let Files = Hosted::Walk::Files::Fn(&Base, Some("rs"));

	let mut Out: Vec<FeatureContract> = Vec::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| Spatial::Path::Slash::Fn(&M!(One |> Lossy)))
			.unwrap_or_else(|_| Spatial::Path::Slash::Fn(&M!(Each |> Lossy)));

		let mut Found =
			Located { Declared: &Declared, Out: &mut Out, Source: &Relative };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	Ok(Out)
}

use std::path::Path;

use super::super::{
	Contract::{Source::Const as SOURCE, Struct::FeatureContract},
	Read::{Declared::Fn as Declared, Located::Struct::ReadLocated as Located},
};

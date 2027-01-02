//! # Protocol::Source::Policy::Fn: every policy value under one root.

/// Every policy value under one root.
pub fn Fn(Root: &Path) -> Result<Vec<SourcePolicy>, Vec<String>> {
	let Files = crate::Protocol::Source::Feature::Read::Files::Fn(
		&Root.join("Configuration/Source"),
	);

	let mut Out: Vec<SourcePolicy> = Vec::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| Spatial::Path::Slash::Fn(&M!(One |> Lossy)))
			.unwrap_or_else(|_| Spatial::Path::Slash::Fn(&M!(Each |> Lossy)));

		let mut Found = Collector {
			Out: &mut Out,

			Owner: Relative.clone(),

			Source: &Relative,
		};

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	match Out.is_empty() {
		true => Err(vec!["no runtime policy value was found".to_string()]),

		false => Ok(Out),
	}
}

use std::path::Path;

use super::{
	Collector::Struct::PolicyCollectorRow as Collector,
	Struct::SourcePolicy,
};

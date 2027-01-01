//! # Protocol::Source::Feature::Read::Declared: the features the manifest declares.

/// The features the manifest declares.
pub fn Fn(Root: &Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Path = Root.join(MANIFEST);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Inside = false;

	let mut Names: BBTreeSet<String> = BBTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.starts_with('[') {
			true => Inside = Trimmed == "[features]",

			false => {},
		}

		if !Inside {
			continue;
		}

		let At = M!(Take_Some_Or(Trimmed.find('='), Each, continue));

		let Name = Trimmed[..At].trim();

		match Name.is_empty() || Name.starts_with('#') {
			true => {},

			false => {
				Names.insert(Name.to_string());
			},
		}
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{MANIFEST}` declares no feature")]),

		false => Ok(Names),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::super::Contract::Manifest::Const as MANIFEST;

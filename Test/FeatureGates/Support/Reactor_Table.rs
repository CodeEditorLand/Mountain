//! # LibraryMountain::Test::FeatureGates::Support::Reactor_Table: parse the `[features]` table

/// One parsed `[features]` table: keys in declaration order (duplicates kept)
/// and the quoted value tokens of each key's first occurrence.
pub struct Table {
	pub Keys: Vec<String>,

	pub Values: BBTreeMap<String, Vec<String>>,
}

/// Reads `Cargo.toml` `[features]` line-wise, tolerating multi-line arrays and
/// trailing comments.
pub fn Fn() -> Table {
	let Text = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
	)
	.expect("Cargo.toml");

	let mut Keys: Vec<String> = Vec::new();

	let mut Values: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut In_Features = false;

	let mut Statement = String::new();

	for Raw in Text.lines() {
		let Line = Strip_Comment(Raw);

		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		if Statement.is_empty() {
			if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
				In_Features = Trimmed == "[features]";

				continue;
			}

			if !In_Features {
				continue;
			}
		}

		if !Statement.is_empty() {
			Statement.push(' ');
		}

		Statement.push_str(Trimmed);

		if Bracket_Depth(&Statement) > 0 {
			continue;
		}

		let Finished = std::mem::take(&mut Statement);

		let Some((Name, Rest)) = Finished.split_once('=') else {
			continue;
		};

		let Key = Name.trim().trim_matches('"').to_string();

		if Key.is_empty() {
			continue;
		}

		let Tokens: Vec<String> =
			Rest.split('"').skip(1).step_by(2).map(str::to_string).collect();

		Keys.push(Key.clone());

		Values.entry(Key).or_insert(Tokens);
	}

	Table { Keys, Values }
}

/// Strips a `#` comment that is outside a double-quoted string.
fn Strip_Comment(Line: &str) -> String {
	let mut Out = String::new();

	let mut In_String = false;

	for Character in Line.chars() {
		match Character {
			'"' => {
				In_String = !In_String;

				Out.push(Character);
			},

			'#' if !In_String => break,

			_ => Out.push(Character),
		}
	}

	Out
}

/// Counts `[` minus `]` outside double-quoted strings.
fn Bracket_Depth(Text: &str) -> i32 {
	let mut Depth = 0;

	let mut In_String = false;

	for Character in Text.chars() {
		match Character {
			'"' => In_String = !In_String,

			'[' if !In_String => Depth += 1,

			']' if !In_String => Depth -= 1,

			_ => {},
		}
	}

	Depth
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

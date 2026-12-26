//! # LibraryMountain::Test::FeatureGates::Support::Cfg_Features: shared test helper

/// Counts `feature = "..."` references per feature across
/// `Configuration/Source`.
pub fn Fn() -> BTreeMap<String, usize> {

	let mut Files = Vec::new();

	Rust_Files(
		&Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source"),

		&mut Files,
	);

	let mut Counts = BTreeMap::new();

	for File in Files {
		let Ok(Text) = fs::read_to_string(&File) else {
			continue;
		};

		let mut Index = 0;

		while let Some(Offset) = Text[Index..].find("feature = \"") {
			let Start = Index + Offset + "feature = \"".len();

			if let Some(End) = Text[Start..].find('"') {
				let Name = &Text[Start..Start + End];

				let mut Bytes = Name.bytes();

				let Valid = Bytes.next().is_some_and(|First| {
					First.is_ascii_alphabetic() || First == b'_'
				}) && Bytes.all(|Byte| {
					Byte.is_ascii_alphanumeric()

						|| matches!(Byte, b'_' | b'-' | b'+')
				});

				if Valid {
					*Counts.entry(Name.to_string()).or_insert(0) += 1;
				}

				Index = Start + End + 1;
			} else {
				break;
			}
		}
	}

	Counts
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

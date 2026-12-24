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

				if !Name.is_empty()
					&& Name.bytes().all(|Byte| Byte.is_ascii_graphic())
				{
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
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Features::Fn as Features;
use crate::Support::ROUTE_FEATURES::Const as ROUTE_FEATURES;
use crate::Support::Rust_Files::Fn as Rust_Files;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

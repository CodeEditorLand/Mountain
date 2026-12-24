//! # LibraryMountain::Test::FeatureGates::Support::Features: shared test helper

/// Reads `Cargo.toml` `[features]` keys plus `default` members.
pub fn Fn() -> (BTreeSet<String>, BTreeSet<String>) {
	let Text = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
	)
	.expect("Cargo.toml");

	let mut Declared = BTreeSet::new();

	let mut Default = BTreeSet::new();

	let mut In_Features = false;

	let mut In_Default = false;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') {
			In_Features = Trimmed == "[features]";

			In_Default = false;

			continue;
		}

		if !In_Features || Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		if In_Default {
			if let Some(Start) = Trimmed.find('"') {
				if let Some(End) = Trimmed[Start + 1..].find('"') {
					Default.insert(
						Trimmed[Start + 1..Start + 1 + End].to_string(),
					);
				}
			}

			if Trimmed.contains(']') {
				In_Default = false;
			}

			continue;
		}

		if let Some((Name, Rest)) = Trimmed.split_once('=') {
			let Name = Name.trim();

			if Name == "default" {
				In_Default = true;

				for Piece in Rest.split('"').skip(1).step_by(2) {
					Default.insert(Piece.to_string());
				}

				if Rest.contains(']') {
					In_Default = false;
				}
			} else if !Name.is_empty() {
				Declared.insert(Name.to_string());
			}
		}
	}

	(Declared, Default)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};
use LibraryMountain::Generated_Transport;
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Cfg_Features::Fn as Cfg_Features;
use crate::Support::ROUTE_FEATURES::Const as ROUTE_FEATURES;
use crate::Support::Rust_Files::Fn as Rust_Files;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

//! # LibraryMountain::Test::FeatureGates::Support::Rust_Files: shared test helper

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};
use LibraryMountain::Generated_Transport;
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Cfg_Features::Fn as Cfg_Features;
use crate::Support::Features::Fn as Features;
use crate::Support::ROUTE_FEATURES::Const as ROUTE_FEATURES;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

/// Recursively collects every `.rs` file under `Dir`.
pub fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	if let Ok(Entries) = fs::read_dir(Dir) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Rust_Files(&Path, Out);
			} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
				Out.push(Path);
			}
		}
	}
}

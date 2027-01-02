//! # LibraryMountain::Test::FeatureGates::Support::Rust_Files: shared test helper

/// Recursively collects every `.rs` file under `Dir`.
pub fn Fn(Dir: &Path, Out: &mut Vec<PathBuf>) {
	Out.extend(TestSupport::SourceTree::Walk::Fn(Dir, &["rs"], &[]));
}

use std::path::{Path, PathBuf};

use LibraryMountain::Generated_Transport;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

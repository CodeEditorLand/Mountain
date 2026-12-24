//! # LibraryMountain::Test::FeatureGates::Features::Every_Cfg_Feature_Is_Declared: Every_Cfg_Feature_Is_Declared

#[test]
fn Fn() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Undeclared:Vec<&String> =
		Counts.keys().filter(|Name| !Declared.contains(*Name)).collect();

	assert!(
		Undeclared.is_empty(),
		"cfg(feature) references undeclared features: {:?}",
		Undeclared
	);
}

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
use crate::Support::Rust_Files::Fn as Rust_Files;
use crate::Support::UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST;

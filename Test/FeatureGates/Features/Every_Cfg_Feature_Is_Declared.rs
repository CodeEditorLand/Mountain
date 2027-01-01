//! # LibraryMountain::Test::FeatureGates::Features::Every_Cfg_Feature_Is_Declared: Every_Cfg_Feature_Is_Declared

#[test]
fn Fn() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Undeclared: Vec<&String> =
		Counts.keys().filter(|Name| !Declared.contains(*Name)).collect();

	assert!(
		Undeclared.is_empty(),
		"cfg(feature) references undeclared features: {:?}",
		Undeclared
	);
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

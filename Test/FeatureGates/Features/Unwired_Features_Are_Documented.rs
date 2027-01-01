//! # LibraryMountain::Test::FeatureGates::Features::Unwired_Features_Are_Documented: Unwired_Features_Are_Documented

#[test]
fn Fn() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Unwired: BBTreeSet<String> = Declared
		.iter()
		.filter(|Name| !Counts.contains_key(*Name))
		.cloned()
		.collect();

	let Allowed: BBTreeSet<String> =
		UNWIRED_ALLOWLIST.iter().map(|Name| Name.to_string()).collect();

	let New_Unwired: Vec<&String> = Unwired.difference(&Allowed).collect();

	let Wired_Now: Vec<&String> = Allowed
		.difference(&Unwired)
		.filter(|Name| !UMBRELLA_ALLOWLIST.contains(&Name.as_str()))
		.collect();

	assert!(
		New_Unwired.is_empty(),
		"declared features that gate no code and are not in \
		 UNWIRED_ALLOWLIST: {:?}",
		New_Unwired
	);

	assert!(
		Wired_Now.is_empty(),
		"UNWIRED_ALLOWLIST entries that now gate code (remove them): {:?}",
		Wired_Now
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
	UNWIRED_ALLOWLIST::{Const as UNWIRED_ALLOWLIST, UMBRELLA_ALLOWLIST},
};

//! # LibraryMountain::Test::FeatureGates::Features::Unwired_Features_Are_Documented: Unwired_Features_Are_Documented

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

#[test]
fn Fn() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Unwired:BTreeSet<String> = Declared
		.iter()
		.filter(|Name| !Counts.contains_key(*Name))
		.cloned()
		.collect();

	let Allowed:BTreeSet<String> =
		UNWIRED_ALLOWLIST.iter().map(|Name| Name.to_string()).collect();

	let New_Unwired:Vec<&String> = Unwired.difference(&Allowed).collect();

	let Wired_Now:Vec<&String> = Allowed.difference(&Unwired).collect();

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

//! # LibraryMountain::Test::FeatureGates::Transport::Generated_Transport_Manifest_Is_Wired: Generated_Transport_Manifest_Is_Wired

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Library =
		fs::read_to_string(Root.join("Configuration/Source/Library.rs"))
			.expect("read Library.rs");

	assert!(
		Library.contains("Generated_Transport")
			&& Library.contains("Generated/Transport/Manifest.rs"),

		"Library.rs must declare the generated transport manifest module"
	);

	assert_eq!(
		Generated_Transport::ENTRY_COLUMNS.ID.len(),

		Generated_Transport::ENTRY_COUNT,

		"packed manifest entry column count"
	);

	assert_eq!(
		Generated_Transport::ENTRY_COLUMNS.Kind.len(),

		Generated_Transport::ENTRY_COUNT,

		"packed manifest entry kind column count"
	);

	assert_eq!(
		Generated_Transport::ENTRY_COLUMNS.Strings[0],

		"",

		"absent-value string pool slot"
	);

	assert_eq!(
		Generated_Transport::Entries().len(),

		Generated_Transport::ENTRY_COUNT,

		"manifest entries count"
	);

	assert_eq!(
		Generated_Transport::CHANNEL_COLUMNS.ID.len(),

		Generated_Transport::CHANNEL_COUNT,

		"packed manifest channel column count"
	);

	assert_eq!(
		Generated_Transport::CHANNEL_COLUMNS.Kind.len(),

		Generated_Transport::CHANNEL_COUNT,

		"packed manifest channel kind column count"
	);

	assert_eq!(
		Generated_Transport::Channels().len(),

		Generated_Transport::CHANNEL_COUNT,

		"manifest channels count"
	);
}

use std::{fs, path::{Path, PathBuf}};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

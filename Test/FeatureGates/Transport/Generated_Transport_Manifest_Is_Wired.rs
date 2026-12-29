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
		Generated_Transport::RAW_ENTRIES.len(),
		Generated_Transport::ENTRY_COUNT,
		"compact manifest entries count"
	);

	assert_eq!(
		Generated_Transport::Entries().len(),
		Generated_Transport::ENTRY_COUNT,
		"manifest entries count"
	);

	assert_eq!(
		Generated_Transport::RAW_CHANNELS.len(),
		Generated_Transport::CHANNEL_COUNT,
		"compact manifest channels count"
	);

	assert_eq!(
		Generated_Transport::Channels().len(),
		Generated_Transport::CHANNEL_COUNT,
		"manifest channels count"
	);

	assert_eq!(
		Generated_Transport::CLASSIFIED.len(),
		Generated_Transport::CLASSIFIED_COUNT,
		"manifest classified count"
	);
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

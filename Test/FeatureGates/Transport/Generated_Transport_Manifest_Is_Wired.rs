//! # LibraryMountain::Test::FeatureGates::Transport::Generated_Transport_Manifest_Is_Wired: Generated_Transport_Manifest_Is_Wired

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
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Library =
		fs::read_to_string(Root.join("Configuration/Source/Library.rs"))
			.expect("read Library.rs");

	assert!(
		Library.contains("Generated_Transport")
			&& Library.contains("Generated/Transport/Manifest.rs"),
		"Library.rs must declare the generated transport manifest module"
	);

	let Entries = Generated_Transport::Entries();

	let Channels = Generated_Transport::Channels();

	assert_eq!(
		Entries.len(),
		Generated_Transport::ENTRY_COUNT,
		"manifest entries count"
	);

	assert_eq!(
		Channels.len(),
		Generated_Transport::CHANNEL_COUNT,
		"manifest channels count"
	);

	assert_eq!(
		Generated_Transport::CLASSIFIED.len(),
		Generated_Transport::CLASSIFIED_COUNT,
		"manifest classified count"
	);
}

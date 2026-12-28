//! # LibraryMountain::Test::FeatureGates::Features::Reactor_Features_Are_Umbrella_Members: Reactor_Features_Are_Umbrella_Members

#[test]
fn Fn() {

	let Table = Reactor_Table();

	let (Declared, Default) = Features();

	let mut Seen:BTreeMap<&str, usize> = BTreeMap::new();

	for Key in &Table.Keys {
		*Seen.entry(Key.as_str()).or_insert(0) += 1;
	}

	let Duplicates:Vec<&str> = Seen
		.iter()
		.filter(|(_, Count)| **Count > 1)
		.map(|(Key, _)| *Key)
		.collect();

	assert!(
		Duplicates.is_empty(),

		"[features] declares duplicate feature names: {:?}",

		Duplicates
	);

	let Reactor:BTreeSet<String> = Table
		.Keys
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	let From_Helper:BTreeSet<String> = Declared
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	assert_eq!(
		Reactor, From_Helper,

		"Reactor feature parse must agree with Support::Features"
	);

	assert!(
		Reactor.contains("ReactorBackend"),

		"Cargo.toml must declare the ReactorBackend umbrella feature"
	);

	let Members = Table
		.Values
		.get("ReactorBackend")
		.expect("ReactorBackend must declare its member list");

	let mut Member_Set:BTreeSet<String> = BTreeSet::new();

	let Member_Duplicates:Vec<String> = Members
		.iter()
		.filter(|Name| !Member_Set.insert((*Name).clone()))
		.cloned()
		.collect();

	assert!(
		Member_Duplicates.is_empty(),

		"ReactorBackend lists duplicate members: {:?}",

		Member_Duplicates
	);

	let Expected:BTreeSet<String> = Reactor
		.iter()
		.filter(|Name| Name.as_str() != "ReactorBackend")
		.cloned()
		.collect();

	let Missing:Vec<&String> = Expected.difference(&Member_Set).collect();

	assert!(
		Missing.is_empty(),

		"declared Reactor* features missing from ReactorBackend: {:?}",

		Missing
	);

	let Unknown:Vec<&String> = Member_Set.difference(&Expected).collect();

	assert!(
		Unknown.is_empty(),

		"ReactorBackend lists undeclared or non-Reactor members: {:?}",

		Unknown
	);

	assert!(
		!Members.iter().any(|Token| Token.starts_with("dep:")),

		"ReactorBackend is an umbrella and must only enable Reactor features"
	);

	let Defaulted:Vec<&String> = Reactor.intersection(&Default).collect();

	assert!(
		Defaulted.is_empty(),

		"Reactor* features are opt-in migration gates and must not be in `default`: {:?}",

		Defaulted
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
	Reactor_Table::Fn as Reactor_Table,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};

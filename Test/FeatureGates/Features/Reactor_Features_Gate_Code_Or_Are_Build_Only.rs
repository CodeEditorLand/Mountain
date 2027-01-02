//! # LibraryMountain::Test::FeatureGates::Features::Reactor_Features_Gate_Code_Or_Are_Build_Only: Reactor_Features_Gate_Code_Or_Are_Build_Only

/// Reactor features that intentionally gate only the build script.
const BUILD_ONLY: &[&str] = &["ReactorBuild"];

/// Umbrella feature that enables the others and gates no code directly.
const UMBRELLA: &str = "ReactorBackend";

#[test]
fn Fn() {
	let Table = Reactor_Table();

	let Counts = Cfg_Features();

	let Build_Tree = Read_Tree("Configuration/Build");

	let Reactor: BBTreeSet<String> = Table
		.Keys
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	let mut Unwired: Vec<String> = Vec::new();

	let mut Build_Only_Missing: Vec<String> = Vec::new();

	let mut Now_Runtime: Vec<String> = Vec::new();

	let mut Dep_Token: Vec<String> = Vec::new();

	let Manifest = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
	)
	.expect("Cargo.toml");

	let Reactor_Dependency = Manifest
		.lines()
		.find(|Line| Line.trim_start().starts_with("Reactor = {"))
		.expect("Cargo.toml must declare the Reactor dependency");

	assert!(
		Reactor_Dependency.contains("workspace = true")
			&& !Reactor_Dependency.contains("optional = true"),
		"the Reactor crate must be an unconditional dependency so shared \
		 owners such as `Reactor::Ring::Ring` compile in default builds: {Reactor_Dependency}"
	);

	for Feature in &Reactor {
		if Feature.as_str() == UMBRELLA {
			continue;
		}

		let Source_Count = Counts.get(Feature).copied().unwrap_or(0);

		let Value = Table.Values.get(Feature).cloned().unwrap_or_default();

		if Value.iter().any(|Token| Token == "dep:Reactor") {
			Dep_Token.push(Feature.clone());
		}

		if BUILD_ONLY.contains(&Feature.as_str()) {
			if Source_Count > 0 {
				Now_Runtime.push(Feature.clone());
			}

			if !Build_Tree.contains(&format!("feature = \"{Feature}\"")) {
				Build_Only_Missing.push(Feature.clone());
			}
		} else if Source_Count == 0 {
			Unwired.push(Feature.clone());
		}
	}

	assert!(
		Unwired.is_empty(),
		"Reactor* features declared in Cargo.toml but gating no \
		 `cfg(feature = ...)` site in Configuration/Source: {:?}. Wire the \
		 feature behind its gate or remove it from Cargo.toml and \
		 ReactorBackend.",
		Unwired
	);

	assert!(
		Build_Only_Missing.is_empty(),
		"build-only Reactor features with no cfg site in Configuration/Build: {:?}",
		Build_Only_Missing
	);

	assert!(
		Now_Runtime.is_empty(),
		"build-only allowlist entries that now gate runtime code (remove them from BUILD_ONLY): {:?}",
		Now_Runtime
	);

	assert!(
		Dep_Token.is_empty(),
		"Reactor* features that still name `dep:Reactor` after the dependency \
		 became unconditional: {:?}",
		Dep_Token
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
	Reactor_Table::Fn as Reactor_Table,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};
//! # LibraryMountain::Test::FeatureGates::Features::Reactor_Features_Gate_Code_Or_Are_Build_Only: Reactor_Features_Gate_Code_Or_Are_Build_Only

/// Reactor features that intentionally gate only the build script.
const BUILD_ONLY:&[&str] = &["ReactorBuild"];

/// Runtime Reactor features that do not need the `Reactor` crate.
const NO_REACTOR_DEP:&[&str] = &["ReactorRuntime", "ReactorBuild"];

/// Umbrella feature that enables the others and gates no code directly.
const UMBRELLA:&str = "ReactorBackend";

#[test]
fn Fn() {

	let Table = Reactor_Table();

	let Counts = Cfg_Features();

	let Build_Tree = Read_Tree("Configuration/Build");

	let Reactor:BTreeSet<String> = Table
		.Keys
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	let mut Unwired:Vec<String> = Vec::new();

	let mut Build_Only_Missing:Vec<String> = Vec::new();

	let mut Now_Runtime:Vec<String> = Vec::new();

	let mut Missing_Dep:Vec<String> = Vec::new();

	for Feature in &Reactor {
		if Feature.as_str() == UMBRELLA {
			continue;
		}

		let Source_Count = Counts.get(Feature).copied().unwrap_or(0);

		let Value = Table.Values.get(Feature).cloned().unwrap_or_default();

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

		if !NO_REACTOR_DEP.contains(&Feature.as_str())

			&& !Value.iter().any(|Token| Token == "dep:Reactor")

		{
			Missing_Dep.push(Feature.clone());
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
		Missing_Dep.is_empty(),

		"runtime Reactor* features that do not enable `dep:Reactor`: {:?}",

		Missing_Dep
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

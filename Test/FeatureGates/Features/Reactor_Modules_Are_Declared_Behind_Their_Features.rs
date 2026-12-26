//! # LibraryMountain::Test::FeatureGates::Features::Reactor_Modules_Are_Declared_Behind_Their_Features: Reactor_Modules_Are_Declared_Behind_Their_Features

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let (Declared, _) = Features();

	let Modules = [
		(
			"ReactorCoverage",

			"Configuration/Source/IPC.rs",

			"Configuration/Source/IPC/ReactorCoverage.rs",
		),

		(
			"ReactorParity",

			"Configuration/Source/IPC.rs",

			"Configuration/Source/IPC/ReactorParity.rs",
		),

		(
			"ReactorSchema",

			"Configuration/Source/IPC.rs",

			"Configuration/Source/IPC/ReactorSchema.rs",
		),

		(
			"ReactorConformance",

			"Configuration/Source/IPC.rs",

			"Configuration/Source/IPC/ReactorConformance.rs",
		),

		(
			"ReactorRpc",

			"Configuration/Source/RPC.rs",

			"Configuration/Source/RPC/ReactorRpc.rs",
		),

		(
			"ReactorProviders",

			"Configuration/Source/Environment/Language.rs",

			"Configuration/Source/Environment/Language/ReactorProviders.rs",
		),
	];

	for (Feature, Parent, Module_File) in Modules {
		assert!(
			Declared.contains(Feature),

			"module feature {Feature} is not declared in Cargo.toml"
		);

		let Text = fs::read_to_string(Root.join(Parent))
			.unwrap_or_else(|Error| panic!("{Parent}: {Error}"));

		let Lines:Vec<&str> = Text.lines().map(str::trim).collect();

		let Declaration = format!("pub mod {Feature};");

		let At = Lines
			.iter()
			.position(|Line| *Line == Declaration.as_str())
			.unwrap_or_else(|| panic!("{Parent} must declare `{Declaration}`"));

		let Attribute = format!("#[cfg(feature = \"{Feature}\")]");

		let mut Previous = At;

		let mut Gated = false;

		while Previous > 0 {
			Previous -= 1;

			let Line = Lines[Previous];

			if Line.is_empty() {
				continue;
			}

			Gated = Line == Attribute;

			break;
		}

		assert!(
			Gated,

			"{Parent}: `{Declaration}` must be immediately preceded by \
			 `{Attribute}`"
		);

		assert!(
			Root.join(Module_File).is_file(),

			"module file {Module_File} is missing"
		);
	}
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

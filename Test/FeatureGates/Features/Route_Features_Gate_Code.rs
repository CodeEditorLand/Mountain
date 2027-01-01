//! # LibraryMountain::Test::FeatureGates::Features::Route_Features_Gate_Code: Route_Features_Gate_Code

#[test]
fn Fn() {

	let (Declared, Default) = Features();

	let Counts = Cfg_Features();

	for Feature in ROUTE_FEATURES {
		assert!(
			Declared.contains(*Feature),

			"route feature {} is not declared",

			Feature
		);

		assert!(
			!Default.contains(*Feature),

			"route feature {} is emitted by the build script, not `default`",

			Feature
		);

		assert!(
			Counts.get(*Feature).copied().unwrap_or(0) > 0,

			"route feature {} gates no cfg site",

			Feature
		);
	}

	let Build = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Composition/Configuration/Source/Pipeline/Emit_Route_Features.rs"),
	)
	.expect("the MountainComposition route feature source is readable");

	assert!(
		Build.contains("Common::Domain::Route::Gate::Features_Of_Preset"),

		"the build script must emit the Route* cfg features through the one route gate owner"
	);

	let Gate = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../Common/Configuration/Source/Domain/Route/Gate.rs"),
	)
	.expect("the Common route gate source is readable");

	for Feature in ROUTE_FEATURES {
		assert!(
			Gate.contains(&format!("\"{Feature}\"")),

			"the route gate owner must know the route feature {Feature}"
		);
	}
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

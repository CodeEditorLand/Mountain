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
			.join("../Maintain/Configuration/Source/Build/Transaction/Mountain/Pipeline/Emit_Route_Features.rs"),
	)
	.expect("the Maintain Mountain build script source is readable");

	assert!(
		Build.contains("Emit_Route_Features"),
		"the build script must emit the Route* cfg features"
	);

	for Feature in ROUTE_FEATURES {
		assert!(
			Build.contains(&format!("\"{Feature}\"")),
			"the build script must know the route feature {Feature}"
		);
	}
}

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

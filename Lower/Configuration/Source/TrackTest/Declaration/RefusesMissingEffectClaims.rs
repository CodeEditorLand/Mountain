//! # TrackTest::Declaration::RefusesMissingEffectClaims: Asserts a missing generated EffectClaims table fails the derivation.

/// Asserts a missing generated `EffectClaims.rs` table fails the derivation.
#[test]
fn Fn() {
	let Root = Tree("missing-effect-claims", "Try!(Shim);", false);

	std::fs::remove_file(
		Root.join("Configuration/Generated/Rest/EffectClaims.rs"),
	)
	.expect("remove the fixture EffectClaims table");

	let Error = match Derive::Fn(&Root) {
		Ok(_) => {
			panic!("the derivation must refuse a missing EffectClaims table")
		},

		Err(Each) => Each.join("\n"),
	};

	assert!(Error.contains("EffectClaims"), "unexpected error: {Error}");
}

use crate::{
	Track::Pipeline::Derive,
	TrackTest::Support::Fixture::Tree::Fn as Tree,
};

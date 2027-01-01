//! # TrackTest::Declaration::RefusesMissingEffectClaims: Asserts missing upstream EffectClaim rows fail the derivation.

/// Asserts a missing `Store::Upstream::EffectClaim` store fails the derivation.
#[test]
fn Fn() {

	let Root = Tree("missing-effect-claims", "Try!(Shim);", false);

	std::fs::remove_file(Root.join("Target/Knowledge.redb"))
		.expect("remove the fixture effect-claim store");

	let Error = match Derive::Fn(&Root) {
		Ok(_) => {
			panic!("the derivation must refuse missing EffectClaim rows")
		},

		Err(Each) => Each.join("\n"),
	};

	assert!(
		Error.contains("effect claim"),

		"unexpected error: {Error}"
	);
}

use crate::{
	Track::Pipeline::Derive,
	TrackTest::Support::Fixture::Tree::Fn as Tree,
};

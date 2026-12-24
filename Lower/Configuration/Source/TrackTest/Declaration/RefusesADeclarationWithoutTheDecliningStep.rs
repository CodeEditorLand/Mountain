//! # TrackTest::Declaration::RefusesADeclarationWithoutTheDecliningStep: Asserts `DECLINING` on a module dispatched with `Try!` fails the derivation.

/// Asserts `DECLINING` on a module dispatched with `Try!` fails the derivation.
#[test]
fn Fn() {
	let Error = match Derive::Fn(&Tree(
		"declaration-without-declining",
		"Try!(Shim);",
		true,
	)) {
		Ok(_) => panic!("the derivation must refuse the mismatch"),

		Err(Each) => Each.join("\n"),
	};

	assert!(
		Error.contains("dispatched with `Try!`"),
		"unexpected error: {Error}"
	);
}

use crate::TrackTest::Support::Fixture::Tree::Fn as Tree;
use crate::Track::Pipeline::Derive;

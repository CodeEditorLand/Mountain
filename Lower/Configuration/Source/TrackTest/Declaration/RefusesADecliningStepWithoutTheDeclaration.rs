//! # TrackTest::Declaration::RefusesADecliningStepWithoutTheDeclaration: Asserts `TryDeclining!` on a module without `DECLINING` fails the derivation.

use crate::TrackTest::Support::Fixture::Tree::Fn as Tree;
use crate::Track::Pipeline::Derive;

/// Asserts `TryDeclining!` on a module without `DECLINING` fails the
/// derivation.
#[test]
fn Fn() {
	let Error = match Derive::Fn(&Tree(
		"declining-without-declaration",
		"TryDeclining!(Shim);",
		false,
	)) {
		Ok(_) => panic!("the derivation must refuse the mismatch"),

		Err(Each) => Each.join("\n"),
	};

	assert!(
		Error.contains("does not declare `DECLINING`"),
		"unexpected error: {Error}"
	);
}

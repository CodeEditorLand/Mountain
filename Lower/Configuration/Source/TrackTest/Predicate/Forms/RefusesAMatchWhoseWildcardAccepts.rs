//! # TrackTest::Predicate::Forms::RefusesAMatchWhoseWildcardAccepts: Asserts a match whose `_` arm returns `true` is `Unsupported`.

/// Asserts a match whose `_` arm returns `true` is `Unsupported`.
#[test]
fn Fn() {

	// `_ => true` makes the predicate accept every method; recording only the
	// literal would understate the claim.
	assert!(matches!(
		Forms::Fn::Fn(&Expression(
			r#"match MethodName { "known" => true, _ => true }"#
		)),

		Predicate::Unsupported(_)
	));
}

use crate::{
	Track::Predicate::{Enum::TrackPredicateType as Predicate, Forms},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};

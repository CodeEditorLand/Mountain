//! # TrackTest::Predicate::Exact::AContradictionAcceptsNothing: Asserts a contradictory conjunction claims no exact name.

use crate::TrackTest::Support::Parse::Expression::Fn as Expression;
use crate::Track::Predicate::Exact;
use crate::Track::Predicate::Forms;

/// Asserts a contradictory conjunction claims no exact name.
#[test]
fn Fn() {
	// `MethodName == "a" && MethodName == "b"` accepts no name, so neither
	// literal may be reported as claimed.

	assert!(
		Exact::Fn::Fn(&Forms::Fn::Fn(&Expression(
			r#"MethodName == "a" && MethodName == "b""#
		)))
		.is_empty()
	);
}

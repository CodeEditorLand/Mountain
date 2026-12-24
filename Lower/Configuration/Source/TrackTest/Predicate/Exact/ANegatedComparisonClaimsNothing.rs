//! # TrackTest::Predicate::Exact::ANegatedComparisonClaimsNothing: Asserts `!=` is `Unsupported` and claims no exact name.

use crate::TrackTest::Support::Parse::Expression::Fn as Expression;
use crate::Track::Predicate::Enum::Type as Predicate;
use crate::Track::Predicate::Exact;
use crate::Track::Predicate::Forms;

/// Asserts `!=` is `Unsupported` and claims no exact name.
#[test]
fn Fn() {
	// `MethodName != "excluded"` has no accepted exact claim for `excluded`.
	// The form is not read, so nothing is claimed.
	let Expression = Expression(r#"MethodName != "excluded""#);

	assert!(matches!(Forms::Fn::Fn(&Expression), Predicate::Unsupported(_)));

	assert!(Exact::Fn::Fn(&Forms::Fn::Fn(&Expression)).is_empty());
}

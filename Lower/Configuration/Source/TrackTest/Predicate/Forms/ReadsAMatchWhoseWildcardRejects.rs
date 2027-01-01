//! # TrackTest::Predicate::Forms::ReadsAMatchWhoseWildcardRejects: Asserts a match whose `_` arm returns `false` becomes `Any` of its literals.

/// Asserts a match whose `_` arm returns `false` becomes `Any` of its
/// literals.
#[test]
fn Fn() {

	assert_eq!(
		Forms::Fn::Fn(&Expression(
			r#"match MethodName { "known" => true, _ => false }"#
		)),

		Predicate::Any(vec![Predicate::Exact("known".to_string())])
	);
}

use crate::{
	Track::Predicate::{Enum::TrackPredicateType as Predicate, Forms},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};

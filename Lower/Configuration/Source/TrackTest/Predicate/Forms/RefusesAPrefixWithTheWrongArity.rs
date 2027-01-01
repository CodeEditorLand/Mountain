//! # TrackTest::Predicate::Forms::RefusesAPrefixWithTheWrongArity: Asserts a prefix call with two arguments is `Unsupported`.

/// Asserts a prefix call with two arguments is `Unsupported`.
#[test]
fn Fn() {

	assert!(matches!(
		Forms::Fn::Fn(&Expression(r#"MethodName.starts_with("a", "b")"#)),

		Predicate::Unsupported(_)
	));
}

use crate::{
	Track::Predicate::{Enum::TrackPredicateType as Predicate, Forms},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};

//! # TrackTest::Predicate::Forms::RefusesAPrefixOnAnotherReceiver: Asserts a prefix on a receiver other than `MethodName` is `Unsupported`.

/// Asserts a prefix on a receiver other than `MethodName` is `Unsupported`.
#[test]
fn Fn() {

	// The receiver decides whether the claim is about the incoming method. A
	// reader that ignored it would record a claim about some other value.
	assert!(matches!(
		Forms::Fn::Fn(&Expression(r#"Other.starts_with("register_")"#)),

		Predicate::Unsupported(_)
	));
}

use crate::{
	Track::Predicate::{Enum::TrackPredicateType as Predicate, Forms},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};

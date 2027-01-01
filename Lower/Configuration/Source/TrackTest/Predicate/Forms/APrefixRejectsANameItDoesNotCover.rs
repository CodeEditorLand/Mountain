//! # TrackTest::Predicate::Forms::APrefixRejectsANameItDoesNotCover: Asserts a prefix rejects `dispose`, is extractable and is not enumerable.

/// Asserts a prefix rejects `dispose`, is extractable and is not enumerable.
#[test]
fn Fn() {

	// For `starts_with("register_")`, `dispose` is not a member and the set is
	// not finite - two different answers to two questions.
	let Form =
		Forms::Fn::Fn(&Expression(r#"MethodName.starts_with("register_")"#));

	assert_eq!(Evaluate::Fn(&Form, "dispose"), Evaluation::False);

	assert!(Extraction::Fn(&Form));

	assert!(!Enumeration::Fn(&Form));
}

use crate::{
	Track::Predicate::{
		Enumeration,
		Evaluate,
		Evaluation::PredicateEvaluation as Evaluation,
		Extraction,
		Forms,
	},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};

//! # TrackTest::Predicate::Exact::KeepsOnlyTheNamesThePredicateProves: Asserts `Exact` drops a name rejected by a `Not` conjunct.

use crate::Track::Predicate::Enum::Type as Predicate;
use crate::Track::Predicate::Exact;

/// Asserts `Exact` drops a name rejected by a `Not` conjunct.
#[test]
fn Fn() {
	// `excluded` is mentioned and rejected; reporting it would manufacture an
	// "unimplemented" finding for a name the predicate never accepts.
	let Form = Predicate::All(vec![
		Predicate::Exact("kept".to_string()),
		Predicate::Not(Box::new(Predicate::Exact(
			"excluded".to_string(),
		))),
	]);

	assert_eq!(Exact::Fn::Fn(&Form), vec!["kept".to_string()]);
}

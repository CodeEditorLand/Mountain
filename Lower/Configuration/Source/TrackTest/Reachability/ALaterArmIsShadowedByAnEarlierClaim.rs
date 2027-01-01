//! # TrackTest::Reachability::ALaterArmIsShadowedByAnEarlierClaim: Asserts an earlier non-declining claim marks a later operation `Shadowed`.

/// Asserts an earlier non-declining claim marks a later operation `Shadowed`
/// by that domain.
#[test]
fn Fn() {

	let Domains = vec![
		Fixture("First", 0, false, "shared", "shared"),

		Fixture("Second", 1, false, "other", "shared"),
	];

	let Rows = crate::Track::Model::Reachability::Fn::Fn(&Domains);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].State, "Shadowed");

	assert_eq!(Rows[0].By, "First");
}

use crate::TrackTest::Support::Fixture::Fixture::Fn as Fixture;

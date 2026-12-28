//! # TrackTest::Reachability::ADecliningDomainNeverShadows: Asserts a declining earlier domain leaves reachability empty.

/// Asserts a declining earlier domain leaves reachability empty.
#[test]
fn Fn() {

	assert!(
		crate::Track::Model::Reachability::Fn::Fn(&vec![
			Fixture("First", 0, true, "shared", "shared"),

			Fixture("Second", 1, false, "other", "shared"),
		])
		.is_empty()
	);
}

use crate::TrackTest::Support::Fixture::Fixture::Fn as Fixture;

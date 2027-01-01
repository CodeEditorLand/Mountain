//! # TrackTest::Reachability::AnUnreadableEarlierClaimLeavesReachabilityUnresolved: Asserts an unreadable earlier claim yields `Unresolved`.

/// Asserts an unreadable earlier claim yields `Unresolved`.
#[test]
fn Fn() {

	let mut First = Fixture("First", 0, false, "shared", "shared");

	First.Predicate = Predicate::Unsupported("Gate::Enabled::Fn()".to_string());

	let Domains = vec![First, Fixture("Second", 1, false, "other", "shared")];

	let Rows = crate::Track::Model::Reachability::Fn::Fn(&Domains);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].State, "Unresolved");
}

use crate::{
	Track::Predicate::Enum::TrackPredicateType as Predicate,
	TrackTest::Support::Fixture::Fixture::Fn as Fixture,
};

//! # TrackTest::Protocol::Wire::ReadsTheSchedulerLanesFromTheirTable: scheduler lane invariants
//!
//! ## Contract
//!
//! - The scheduler lane table is read from its declaration and is non-empty.
//! - Every lane is a named priority (`High` or `Low`); the default is not a row,
//!   so "named Normal" and "fell through" stay distinguishable.
//! - Both explicit lanes are present in the table.
//!
//! ## Limits
//!
//! - The exact lane count is owned by the priority table and its freshness
//!   gate; not pinned here.

/// Asserts the lane table has only explicit, named lanes with no default row.
#[test]
fn Fn() {

	let Rows = M!(Take_Ok(
		crate::Protocol::Source::Priority::Fn::Fn(&Root()),

		Each,

		Each,

		{ panic!("the lane table must be readable:\n{}", Each.join("\n")) }
	));

	assert!(!Rows.is_empty());

	let High = Rows.iter().filter(|Each| Each.Lane == "High").count();

	let Low = Rows.iter().filter(|Each| Each.Lane == "Low").count();

	assert!(High > 0);

	assert!(Low > 0);

	assert!(
		Rows.iter()
			.all(|Each| matches!(Each.Lane.as_str(), "High" | "Low")),

		"the default lane must never be a row"
	);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;

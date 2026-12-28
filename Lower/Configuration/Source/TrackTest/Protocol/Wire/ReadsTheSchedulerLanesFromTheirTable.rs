//! # TrackTest::Protocol::Wire::ReadsTheSchedulerLanesFromTheirTable: Asserts 12 lanes: 8 High, 4 Low, and no Normal row.

/// Asserts 12 lanes: 8 High, 4 Low, and no Normal row.
#[test]
fn Fn() {

	let Rows = M!(Take_Ok(
		crate::Protocol::Source::Priority::Fn::Fn(&Root()),

		Each,

		Each,

		{ panic!("the lane table must be readable:\n{}", Each.join("\n")) }
	));

	let High = Rows.iter().filter(|Each| Each.Lane == "High").count();

	let Low = Rows.iter().filter(|Each| Each.Lane == "Low").count();

	println!("lanes={} high={} low={}", Rows.len(), High, Low);

	assert_eq!(Rows.len(), 12);

	assert_eq!(High, 8);

	assert_eq!(Low, 4);

	// The default is not a row, so "named Normal" and "fell through" stay
	// distinguishable.
	assert!(Rows.iter().all(|Each| Each.Lane != "Normal"));
}

use crate::TrackTest::Support::Model::Root::Fn as Root;

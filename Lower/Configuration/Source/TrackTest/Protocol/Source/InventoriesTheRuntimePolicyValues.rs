//! # TrackTest::Protocol::Source::InventoriesTheRuntimePolicyValues: Asserts policy values are found with non-empty owners and positive lines.

/// Asserts policy values are found with non-empty owners and positive lines.
#[test]
fn Fn() {

	let Rows = M!(Take_Ok(
		crate::Protocol::Source::Policy::Fn::Fn(&Root()),

		Each,

		Each,

		{ panic!("the policy values must be readable:\n{}", Each.join("\n")) }
	));

	println!("policy values: {}", Rows.len());

	for Each in Rows.iter().take(6) {
		println!(
			"{}:{} {} {}={}",

			Each.Source, Each.Line, Each.Owner, Each.Call, Each.Value
		);
	}

	assert!(!Rows.is_empty());

	assert!(Rows.iter().all(|Each| Each.Line > 0 && !Each.Owner.is_empty()));
}

use crate::TrackTest::Support::Model::Root::Fn as Root;

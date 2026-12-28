//! # TrackTest::Declaration::ReadsTheEffectClaimTable: Asserts claim rows group by domain in source order.

/// Asserts claim rows group by domain in source order.
#[test]
fn Fn() {

	let Table = ClaimTable(
		"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"one\", \"Exact\"), \
		 (\"A\", \"pre\", \"Prefix\"), (\"B\", \"suf\", \"Suffix\"), \
		 (\"B\", \"*\", \"Gate\")];",
	);

	assert_eq!(
		Table.get("A").unwrap(),

		&vec![
			("one".to_string(), "Exact".to_string()),

			("pre".to_string(), "Prefix".to_string()),
		]
	);

	assert_eq!(
		Table.get("B").unwrap(),

		&vec![
			("suf".to_string(), "Suffix".to_string()),

			("*".to_string(), "Gate".to_string()),
		]
	);
}

use crate::TrackTest::Support::Parse::ClaimTable::Fn as ClaimTable;

//! # TrackTest::Declaration::RefusesAnUnreadableClaimRow: Asserts malformed claim rows, unknown kinds, duplicates and a missing table are refused.

/// Asserts malformed claim rows, unknown kinds, duplicates and a missing table
/// are refused.
#[test]
fn Fn() {

	assert!(
		ClaimError(
			"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\", \
			 \"Bogus\")];"
		)
		.contains("unknown claim kind")
	);

	assert!(
		ClaimError(
			"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\", \
			 \"Exact\"), (\"A\", \"m\", \"Exact\")];"
		)
		.contains("duplicate claim row")
	);

	assert!(
		ClaimError("pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\")];")
			.contains("not a triple")
	);

	assert!(
		ClaimError("pub fn Matches() {}").contains("no `Rows` claim table")
	);
}

use crate::TrackTest::Support::Parse::ClaimError::Fn as ClaimError;

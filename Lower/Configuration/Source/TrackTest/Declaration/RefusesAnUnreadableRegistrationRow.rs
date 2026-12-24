//! # TrackTest::Declaration::RefusesAnUnreadableRegistrationRow: Asserts malformed registration rows, an empty table and a missing table are refused.

use crate::TrackTest::Support::Parse::TableError::Fn as TableError;

/// Asserts malformed registration rows, an empty table and a missing table are
/// refused.
#[test]
fn Fn() {
	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::Enum)] = &[(\"a\", \
			 other())];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::Enum)] = &[(wire, \
			 ProviderType::Enum::Hover)];"
		)
		.contains("not a string")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::Enum)] = &[(\"a\", \
			 ProviderType::Hover)];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::Enum)] = &[];"
		)
		.contains("declares no row")
	);

	assert!(
		TableError("pub fn Fn() {}").contains("no `REGISTRATION` table")
	);
}

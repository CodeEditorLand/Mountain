//! # TrackTest::Declaration::RefusesAnUnreadableRegistrationRow: Asserts malformed registration rows, an empty table and a missing table are refused.

/// Asserts malformed registration rows, an empty table and a missing table are
/// refused.
#[test]
fn Fn() {
	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[(\"a\", \
			 other())];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[(wire, \
			 ProviderType::DTOProviderType::Hover)];"
		)
		.contains("not a string")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[(\"a\", \
			 ProviderType::Hover)];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[];"
		)
		.contains("declares no row")
	);

	assert!(TableError("pub fn Fn() {}").contains("no `REGISTRATION` table"));
}

use crate::TrackTest::Support::Parse::TableError::Fn as TableError;

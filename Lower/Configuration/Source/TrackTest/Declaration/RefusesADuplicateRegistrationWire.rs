//! # TrackTest::Declaration::RefusesADuplicateRegistrationWire: Asserts a duplicated wire is refused.

/// Asserts a duplicated wire is refused.
#[test]
fn Fn() {

	let Error = TableError(
		"pub const Const:&[(&str, ProviderType::DTOProviderType)] = &[(\"a\", \
		 ProviderType::DTOProviderType::Hover), (\"a\", ProviderType::DTOProviderType::Rename)];",
	);

	assert!(Error.contains("duplicate wire: a"), "unexpected error: {Error}");
}

use crate::TrackTest::Support::Parse::TableError::Fn as TableError;

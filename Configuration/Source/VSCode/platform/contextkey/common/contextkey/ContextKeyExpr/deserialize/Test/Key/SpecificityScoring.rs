//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Key::SpecificityScoring: specificity counts leaf terms and is zero for an empty clause

/// Asserts specificity counts leaf terms and is zero for an empty clause.
#[test]
fn SpecificityScoring() {
	assert_eq!(
		SpecificityOf(&Parse("editorTextFocus && !inQuickOpen").unwrap()),
		2
	);

	assert_eq!(SpecificityOf(&Parse("editorTextFocus").unwrap()), 1);

	assert_eq!(SpecificityOf(&Parse("").unwrap()), 0);
}

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Key::SpecificityOf::Fn as SpecificityOf;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Parse::Fn as Parse;

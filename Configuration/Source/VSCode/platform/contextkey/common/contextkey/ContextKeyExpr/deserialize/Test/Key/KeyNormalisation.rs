//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Key::KeyNormalisation: modifier aliases, canonical ordering and chord spacing

/// Asserts modifier aliases, canonical ordering and chord spacing.
#[test]
fn KeyNormalisation() {
	assert_eq!(NormalizeKeyExpression("CMD+Shift+p"), "shift+cmd+p");

	assert_eq!(NormalizeKeyExpression("meta+shift+P"), "shift+cmd+p");

	assert_eq!(NormalizeKeyExpression("Ctrl+K  Ctrl+C"), "ctrl+k ctrl+c");

	assert_eq!(NormalizeKeyExpression("option+Tab"), "alt+tab");
}

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Key::NormalizeKeyExpression::Fn as NormalizeKeyExpression;

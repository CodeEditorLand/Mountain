//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Key::SpecificityOf: clause specificity score

/// Count the leaf terms of a clause - the precedence score used to break
/// conflicts between bindings of equal source weight (a binding guarded
/// by `editorTextFocus && !inQuickOpen` beats one guarded by
/// `editorTextFocus` which beats one with no clause).
pub(crate) fn Fn(Expression:&WhenExpression) -> u32 {

	match Expression {
		WhenExpression::True | WhenExpression::False => 0,

		WhenExpression::Not(Inner) => self::Fn(Inner),

		WhenExpression::And(Parts) | WhenExpression::Or(Parts) => {
			Parts.iter().map(self::Fn).sum()
		},

		_ => 1,
	}
}

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract::WhenExpression::Enum as WhenExpression;

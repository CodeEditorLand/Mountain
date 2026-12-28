//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::BooleanOperatorsAndPrecedence: boolean operators

/// Asserts `&&` binds tighter than `||` and `!` negates.
#[test]
fn BooleanOperatorsAndPrecedence() {

	let Context = json!({ "a": true, "b": false, "c": true });

	assert!(EvaluateClause(Some("a && c"), &Context));

	assert!(!EvaluateClause(Some("a && b"), &Context));

	// && binds tighter than ||: b && b || a == (b && b) || a
	assert!(EvaluateClause(Some("b && b || a"), &Context));

	assert!(!EvaluateClause(Some("b && (b || a)"), &Context));

	assert!(EvaluateClause(Some("!b"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

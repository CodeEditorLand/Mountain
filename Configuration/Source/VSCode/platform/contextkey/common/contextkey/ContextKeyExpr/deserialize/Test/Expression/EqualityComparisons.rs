//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::EqualityComparisons: string-coerced equality and inequality comparisons

/// Asserts string-coerced equality and inequality comparisons.
#[test]
fn EqualityComparisons() {
	let Context = json!({ "debugState": "inactive", "groupCount": 2, "resourceLangId": "python" });

	assert!(EvaluateClause(Some("resourceLangId == python"), &Context));

	assert!(EvaluateClause(Some("resourceLangId == 'python'"), &Context));

	assert!(EvaluateClause(Some("debugState != 'running'"), &Context));

	assert!(EvaluateClause(Some("groupCount == 2"), &Context));

	assert!(!EvaluateClause(Some("resourceLangId == rust"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::NumericComparisons: numeric `<`, `<=`, `>` and `>=` comparisons, including a missing key

/// Asserts numeric `<`, `<=`, `>` and `>=` comparisons, including a
/// missing key.
#[test]
fn NumericComparisons() {
	let Context = json!({ "groupCount": 3 });

	assert!(EvaluateClause(Some("groupCount > 2"), &Context));

	assert!(EvaluateClause(Some("groupCount >= 3"), &Context));

	assert!(!EvaluateClause(Some("groupCount < 3"), &Context));

	assert!(!EvaluateClause(Some("missing > 0"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

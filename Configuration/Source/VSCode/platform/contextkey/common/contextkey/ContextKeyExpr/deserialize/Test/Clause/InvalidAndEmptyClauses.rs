//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Clause::InvalidAndEmptyClauses: absent and blank clauses activate while malformed clauses deactivate

/// Asserts absent and blank clauses activate while malformed clauses
/// deactivate.
#[test]
fn InvalidAndEmptyClauses() {
	let Context = json!({});

	assert!(EvaluateClause(None, &Context));

	assert!(EvaluateClause(Some("   "), &Context));

	assert!(!EvaluateClause(Some("a &&"), &Context));

	assert!(!EvaluateClause(Some("a & b"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

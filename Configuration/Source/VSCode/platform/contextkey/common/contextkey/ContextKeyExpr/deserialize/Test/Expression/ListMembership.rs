//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::ListMembership: `in` and `not in` membership over arrays, maps and strings

/// Asserts `in` and `not in` over arrays, maps and strings.
#[test]
fn ListMembership() {
	let Context = json!({ "a": "a", "resourceExtname": ".rs", "supportedExtensions": [".rs", ".toml"], "viewMap": { "a": 1 } });

	assert!(EvaluateClause(
		Some("resourceExtname in supportedExtensions"),
		&Context
	));

	assert!(!EvaluateClause(
		Some("resourceExtname not in supportedExtensions"),
		&Context
	));

	assert!(EvaluateClause(Some("a in viewMap"), &Context));

	assert!(!EvaluateClause(Some("missing in viewMap"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

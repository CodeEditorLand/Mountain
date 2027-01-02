//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::BareKeyTruthiness: bare keys use JavaScript truthiness and missing keys are false

/// Asserts bare keys use JavaScript truthiness and missing keys are false.
#[test]
fn BareKeyTruthiness() {
	let Context =
		json!({ "count": 0, "editorTextFocus": true, "emptyText": "" });

	assert!(EvaluateClause(Some("editorTextFocus"), &Context));

	assert!(!EvaluateClause(Some("emptyText"), &Context));

	assert!(!EvaluateClause(Some("count"), &Context));

	assert!(!EvaluateClause(Some("missingKey"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

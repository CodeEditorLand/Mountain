//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::RegexMatching: `=~` regex matching honours the `i` flag

/// Asserts `=~` regex matching honours the `i` flag.
#[test]
fn RegexMatching() {
	let Context = json!({ "resourceFilename": "Main.RS" });

	assert!(EvaluateClause(Some("resourceFilename =~ /\\.rs$/i"), &Context));

	assert!(!EvaluateClause(Some("resourceFilename =~ /\\.ts$/"), &Context));
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

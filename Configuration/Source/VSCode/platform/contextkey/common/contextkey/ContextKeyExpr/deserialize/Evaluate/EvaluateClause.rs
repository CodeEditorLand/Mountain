//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause: parse and evaluate a clause

/// Parse + evaluate in one step. An unparseable clause deactivates the
/// guarded item (`false`), matching VS Code's behaviour for invalid
/// expressions; an absent clause activates it (`true`).
pub(crate) fn Fn(Clause: Option<&str>, Context: &Value) -> bool {
	match Clause {
		None => true,

		Some(Source) => {
			match super::super::Parse::Fn(Source) {
				Ok(Expression) => super::Fn(&Expression, Context),

				Err(_) => false,
			}
		},
	}
}

use serde_json::Value;

//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingEvaluateWhen: evaluate a when clause
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:evaluateWhen`; evaluates argument 0 (when clause) against
//!   argument 1 (context object) via `deserialize::EvaluateClause` and returns
//!   the boolean as JSON. When argument 1 is absent or not an object, the
//!   clause is evaluated against the provider's live context snapshot
//!   (`Keybinding::WorkbenchKeybinding::EvaluateWhenClause`: workspace trust,
//!   folder count, open documents and terminals).
//! - `MUST` answer `true` for an absent or empty clause and `false` for an
//!   unparseable clause (mechanism: `deserialize::EvaluateClause`).
//! - `MUST` use the provider's live `EvaluateWhenClause` context when argument
//!   1 is missing or not an object (mechanism: `filter(|V| V.is_object())` +
//!   `Keybinding::WorkbenchKeybinding::EvaluateWhenClause`).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - The live-context fallback reads Mountain's state snapshot, not Sky's live
//!   context store; a caller-supplied object still takes precedence.
//! - A non-string clause argument is treated as absent and answers `true`.

/// Evaluates the clause in argument 0 against the context object in argument 1.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Clause = Arguments.first().and_then(|V| V.as_str());

	if let Some(Context) = Arguments.get(1).filter(|V| V.is_object()) {
		return Ok(json!(deserialize::Evaluate::EvaluateClause::Fn(
			Clause, Context
		)));
	}

	// No caller snapshot: evaluate against the provider's live state context
	// (workspace trust, folder count, open documents, terminals).
	let Provider: Arc<dyn Common::Keybinding::WorkbenchKeybinding> =
		RunTime.Environment.Require();

	Ok(json!(
		(match Clause {
			Some(Clause) if !Clause.is_empty() => {
				Provider
					.EvaluateWhenClause(Clause.to_string())
					.await
					.unwrap_or(false)
			},

			_ => true,
		})
	))
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Keybinding::WorkbenchKeybinding as _,
};
use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
};

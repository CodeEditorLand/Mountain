//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingEvaluateWhen: evaluate a when clause
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `keybinding:evaluateWhen`; evaluates argument 0 (when clause) against
//!   argument 1 (context object) via `WhenClause::EvaluateClause` and returns
//!   the boolean as JSON.
//! - `MUST` answer `true` for an absent or empty clause and `false` for an
//!   unparseable clause (mechanism: `WhenClause::EvaluateClause`).
//! - `MUST` treat a missing or non-object context as `{}` (mechanism:
//!   `filter(|V| V.is_object()).unwrap_or(&EmptyContext)`).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Evaluates only against the caller-supplied snapshot; it does not read
//!   Sky's live context store.
//! - A non-string clause argument is treated as absent and answers `true`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	Environment::Utility::WhenClause,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

/// Evaluates the clause in argument 0 against the context object in argument 1.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	_RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Clause = Arguments.first().and_then(|V| V.as_str());

	let EmptyContext = json!({});

	let Context =
		Arguments.get(1).filter(|V| V.is_object()).unwrap_or(&EmptyContext);

	Ok(json!(WhenClause::EvaluateClause(Clause, Context)))
}

//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingEvaluateWhen
//!
//! ## What this is
//!
//! Wire method `keybinding:evaluateWhen` with `[whenClause, contextSnapshot]`:
//! evaluates a when-clause against the caller-supplied context object (Sky owns
//! the live store; Mountain only sees snapshots).
//!
//! ## What it refuses
//!
//! - An unparseable clause: `false` (VS Code semantics); missing/empty clause:
//!   `true`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	Environment::Utility::WhenClause,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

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

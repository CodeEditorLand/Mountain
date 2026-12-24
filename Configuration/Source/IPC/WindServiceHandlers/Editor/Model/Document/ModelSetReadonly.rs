//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelSetReadonly: toggle a model's read-only flag
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:setReadonly`; parses `Arguments[0]` as the document URI and
//!   `Arguments[1]` as a boolean, calls
//!   `MountainEnvironment::SetDocumentReadonly` (which updates the open
//!   document and sends `$acceptReadonlyStateChanged`) and returns `{ changed,
//!   readonly, uri }`.
//! - Refuses a missing or non-string URI, a missing or non-boolean flag and a
//!   provider error as an `Err(String)` naming `model:setReadonly`.
//!
//! ## Limits
//!
//! - Only open documents are accepted; an unknown URI is a provider error, not
//!   an implicit open.
//! - The reply reports the requested flag; `changed` is whether the stored flag
//!   actually differed.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

/// Sets or clears the read-only flag of an open document.
///
/// # Errors
///
/// Returns an error string when the URI or boolean argument is missing or
/// malformed, or when the provider refuses the update.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "model:setReadonly requires uri".to_string())?
		.to_owned();

	let IsReadonly =
		Arguments.get(1).and_then(Value::as_bool).ok_or_else(|| {
			"model:setReadonly requires boolean readonly".to_string()
		})?;

	let Parsed = url::Url::parse(&URI)
		.map_err(|Error| format!("model:setReadonly invalid uri: {}", Error))?;

	let Changed = RunTime
		.Environment
		.SetDocumentReadonly(&Parsed, IsReadonly)
		.await
		.map_err(|Error| format!("model:setReadonly failed: {}", Error))?;

	Ok(json!({
		"changed": Changed,
		"readonly": IsReadonly,
		"uri": URI,
	}))
}

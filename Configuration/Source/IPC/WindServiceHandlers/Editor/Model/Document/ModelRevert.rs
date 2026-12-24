//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelRevert: reload a model from disk
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:revert`; parses `Arguments[0]` as the document URI, calls
//!   `MountainEnvironment::RevertDocument` (which reloads the open `file://`
//!   document from disk, clears `IsDirty` and sends a full-content
//!   `$acceptModelChanged` plus `$acceptDirtyStateChanged`) and returns
//!   `{ reverted, uri }`.
//! - Refuses a missing or non-string URI and a provider error (non-file URI,
//!   unknown document, read failure) as an `Err(String)` naming `model:revert`.
//!
//! ## Limits
//!
//! - Disk bytes are decoded as UTF-8 only; non-UTF-8 content is refused.
//! - The document's encoding setting is not consulted when decoding.

/// Reloads an open `file://` document from disk and clears its dirty flag.
///
/// # Errors
///
/// Returns an error string when the URI argument is missing or malformed, or
/// when the provider refuses the revert.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "model:revert requires uri".to_string())?
		.to_owned();

	let Parsed = url::Url::parse(&URI)
		.map_err(|Error| format!("model:revert invalid uri: {}", Error))?;

	let Reverted = RunTime
		.Environment
		.RevertDocument(&Parsed)
		.await
		.map_err(|Error| format!("model:revert failed: {}", Error))?;

	Ok(json!({
		"reverted": Reverted,
		"uri": URI,
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

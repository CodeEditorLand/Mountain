//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelSetEncoding: change a model's encoding
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:setEncoding`; parses `Arguments[0]` as the document URI and
//!   `Arguments[1]` as the encoding name, calls
//!   `MountainEnvironment::SetDocumentEncoding` (which updates the open
//!   document and sends `$acceptEncodingChanged`) and returns `{ changed,
//!   encoding, uri }`.
//! - Refuses a missing or non-string URI, a missing or non-string encoding, an
//!   empty encoding and a provider error as an `Err(String)` naming
//!   `model:setEncoding`.
//!
//! ## Limits
//!
//! - The encoding name is stored verbatim; it is not validated against a known
//!   codec table and the file is not re-decoded.
//! - Only open documents are accepted; an unknown URI is a provider error.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

/// Sets the encoding of an open document.
///
/// # Errors
///
/// Returns an error string when the URI or encoding argument is missing or
/// malformed, or when the provider refuses the update.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "model:setEncoding requires uri".to_string())?
		.to_owned();

	let Encoding = Arguments
		.get(1)
		.and_then(Value::as_str)
		.ok_or_else(|| "model:setEncoding requires encoding".to_string())?
		.to_owned();

	if Encoding.trim().is_empty() {
		return Err("model:setEncoding requires a non-empty encoding".into());
	}

	let Parsed = url::Url::parse(&URI)
		.map_err(|Error| format!("model:setEncoding invalid uri: {}", Error))?;

	let Changed = RunTime
		.Environment
		.SetDocumentEncoding(&Parsed, &Encoding)
		.await
		.map_err(|Error| format!("model:setEncoding failed: {}", Error))?;

	Ok(json!({
		"changed": Changed,
		"encoding": Encoding,
		"uri": URI,
	}))
}

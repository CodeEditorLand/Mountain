//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelGetAll: snapshot every open text model
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: returns a JSON array with `{
//!   uri, content, version, languageId }` for every open text model.
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Reads only the in-memory document registry; it does not read disk and does
//!   not include closed documents.

/// Returns snapshots of every open text model.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	Ok(Value::Array(
		RunTime
			.Environment
			.ApplicationState
			.Feature
			.Documents
			.GetAll()
			.into_iter()
			.map(|(URI, Document)| {
				json!({
					"content": Document.Lines.join(&Document.EOL),
					"languageId": Document.LanguageIdentifier,
					"uri": URI,
					"version": Document.Version,
				})
			})
			.collect::<Vec<_>>(),
	))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

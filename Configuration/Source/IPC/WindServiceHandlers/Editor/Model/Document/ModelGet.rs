//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelGet: snapshot one open text model
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:get`; returns `{ uri, content, version, languageId }` for one open
//!   text model, or `null` when it is not open; `content` is `Lines` rejoined
//!   with the document's `EOL`.
//! - Refuses a missing or non-string URI by returning `"model:get requires
//!   uri"` (mechanism: `M!`/`Require`).
//!
//! ## Limits
//!
//! - Reads only the in-memory document registry; it never touches disk.

/// Returns one open text model's snapshot, or `null` when it is not open.
///
/// # Errors
///
/// Returns `model:get requires uri` when the first argument is missing or not
/// a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("model:get requires uri")
	)?;

	match RunTime.Environment.ApplicationState.Feature.Documents.Get(URI) {
		None => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Model:ModelGet",
				),
			)
		},

		Some(Document) => {
			Ok(json!({
				"content": Document.Lines.join(&Document.EOL),
				"languageId": Document.LanguageIdentifier,
				"uri": URI,
				"version": Document.Version,
			}))
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

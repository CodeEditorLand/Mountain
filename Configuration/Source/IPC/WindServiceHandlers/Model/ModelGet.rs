//! # Mountain::IPC::WindServiceHandlers::Model::ModelGet
//!
//! ## What this is
//!
//! Wire method `model:get`: snapshots one open text model as
//! `{ uri, content, version, languageId }` (or `null` when not open); `content`
//! is rejoined from `Lines` using the document's EOL to match VS Code's
//! `TextDocument.getText()`.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: `"model:get requires uri"`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("model:get requires uri")
	)?;

	match RunTime.Environment.ApplicationState.Feature.Documents.Get(URI) {
		None => Ok(Value::Null),

		Some(Document) => {
			Ok(json!({
				"uri": URI,
				"content": Document.Lines.join(&Document.EOL),
				"version": Document.Version,
				"languageId": Document.LanguageIdentifier,
			}))
		},
	}
}

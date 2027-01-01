//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelClose: close an open text model
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `model:close`; removes the URI entry from
//!   `ApplicationState.Feature.Documents` and returns `null`.
//! - `MUST` be idempotent for a URI that is already closed (mechanism: document
//!   map `Remove`).
//! - Refuses a missing or non-string URI by returning `"model:close requires
//!   uri"` (mechanism: `Option`/`ok_or`).
//!
//! ## Limits
//!
//! - Does not check whether the URI was open before removing it and does not
//!   notify Cocoon.

/// Closes one text model by removing its URI from the document registry.
///
/// # Errors
///
/// Returns `model:close requires uri` when the first argument is missing or
/// not a string.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("model:close requires uri".to_string())?;

	#[cfg(not(feature = "ReactorDocuments"))]
	RunTime.Environment.ApplicationState.Feature.Documents.Remove(URI);

	#[cfg(feature = "ReactorDocuments")]
	RunTime.Environment.ApplicationState.Feature.Documents.Remove(URI).await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Model:ModelClose",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

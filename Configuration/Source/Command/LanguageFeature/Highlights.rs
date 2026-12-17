//! # Mountain::Command::LanguageFeature::Highlights
//!
//! ## What this is
//!
//! Document-highlights implementation for the command wrapper: validates the
//! request, parses the URI and position and invokes
//! `ProvideDocumentHighlights`.
//!
//! ## What it refuses
//!
//! - Invalid requests, URI or position parse failures: error strings.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::{DTO::Position, Registry},
};
use serde_json::Value;
use tauri::{AppHandle, Wry};
use url::Url;

use super::{
	InvokeProvider::invoke_provider,
	Validation::validate_language_feature_request,
};
use crate::dev_log;

/// Implementation of document highlights command - called by the command
/// wrapper in the parent module.
pub(super) async fn provide_document_highlights_impl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing document highlights for: {} at {:?}",
		uri,
		position
	);

	validate_language_feature_request("document_highlights", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::Struct =
		serde_json::from_value(position.clone())
			.map_err(|error| format!("Failed to parse position: {}", error))?;

	invoke_provider(application_handle, |provider| {
		async move {
			let result = provider
				.ProvideDocumentHighlights(document_uri, position_dto)
				.await?;

			Ok(serde_json::to_value(result)?)
		}
	})
	.await
}

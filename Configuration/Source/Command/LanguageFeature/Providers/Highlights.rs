//! # LibraryMountain::Command::LanguageFeature::Providers::Highlights: document-highlights command implementation
//!
//! ## Contract
//!
//! - `ProvideDocumentHighlightsImpl(application_handle, uri, position) ->
//!   Result<Value, String>`: validates the request, parses `uri` and `position`
//!   as `Position::DTOPosition`, and invokes `ProvideDocumentHighlights`, returning
//!   the JSON-encoded result.
//! - Refuses invalid request parameters, an unparseable `uri`, a `position`
//!   that fails DTO deserialisation, provider errors and JSON serialisation
//!   errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse or validate `position` beyond the `line` and `character`
//!   checks and the DTO deserialisation.
//! - Does not create or forward a cancellation token.

/// Validates the request, parses `uri` and `position`, and delegates to the
/// provider's `ProvideDocumentHighlights`.
///
/// # Errors
///
/// Returns an error string when validation fails, `uri` is not a valid URL,
/// `position` cannot be deserialised, the provider returns an error, or the
/// result cannot be serialised.
pub(in crate::Command::LanguageFeature) async fn ProvideDocumentHighlightsImpl(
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

	ValidateLanguageFeatureRequest("document_highlights", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::DTOPosition = M!(serde_json::from_value(position.clone()) |> Context("Failed to parse position"))?;

	InvokeProvider(application_handle, |provider| {
		async move {
			Ok(serde_json::to_value(
				provider
					.ProvideDocumentHighlights(document_uri, position_dto)
					.await?,
			)?)
		}
	})
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{DTO::Position, Registry},
};

use serde_json::Value;

use tauri::{AppHandle, Wry};

use url::Url;

use crate::{
	Command::LanguageFeature::Support::{
		InvokeProvider::InvokeProvider,
		Validation::ValidateLanguageFeatureRequest,
	},
	dev_log,
};

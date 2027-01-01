//! # LibraryMountain::Command::LanguageFeature::Providers::Completions: completions command implementation
//!
//! ## Contract
//!
//! - `ProvideCompletionsImpl(application_handle, uri, position, context) ->
//!   Result<Value, String>`: validates the request, parses `uri`, `position` as
//!   `Position::DTOPosition` and `context` as
//!   `CompletionContext::DTOCompletionContext`, and invokes
//!   `ProvideCompletions` with a `None` cancellation token, returning the
//!   JSON-encoded result.
//! - Refuses invalid request parameters, an unparseable `uri`, a `position` or
//!   `context` that fails DTO deserialisation, provider errors and JSON
//!   serialisation errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not supply a cancellation token (`None`); cancellation is not wired.
//! - Does not inspect or filter the returned completion list.

/// Validates the request, parses `uri`, `position` and `context` into their
/// DTOs, and delegates to the provider's `ProvideCompletions` with a `None`
/// cancellation token.
///
/// # Errors
///
/// Returns an error string when validation fails, `uri` is not a valid URL,
/// `position` or `context` cannot be deserialised, the provider returns an
/// error, or the result cannot be serialised.
pub(in crate::Command::LanguageFeature) async fn ProvideCompletionsImpl(
	application_handle: AppHandle<Wry>,

	uri: String,

	position: Value,

	context: Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing completions for: {} at {:?}",
		uri,
		position
	);

	ValidateLanguageFeatureRequest("completions", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto: Position::DTOPosition = M!(serde_json::from_value(position.clone()) |> Context("Failed to parse position"))?;

	let context_dto: CompletionContext::DTOCompletionContext = M!(serde_json::from_value(context.clone()) |> Context("Failed to parse context"))?;

	InvokeProvider(application_handle, |provider| {
		async move {
			// Cancellation token currently not used, pass None

			Ok(serde_json::to_value(
				provider
					.ProvideCompletions(
						document_uri,
						position_dto,
						context_dto,
						None,
					)
					.await?,
			)?)
		}
	})
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{CompletionContext, Position},
		Registry,
	},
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

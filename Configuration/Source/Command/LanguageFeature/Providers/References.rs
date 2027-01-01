//! # LibraryMountain::Command::LanguageFeature::Providers::References: references command implementation
//!
//! ## Contract
//!
//! - `ProvideReferencesImpl(application_handle, uri, position, context) ->
//!   Result<Value, String>`: validates the request, parses `uri` and `position`
//!   as `Position::DTOPosition`, and invokes `ProvideReferences` with the raw
//!   `context` value, returning the JSON-encoded result.
//! - Refuses invalid request parameters, an unparseable `uri`, a `position`
//!   that fails DTO deserialisation, provider errors and JSON serialisation
//!   errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse or validate `context`; it is forwarded as raw `Value`.
//! - Does not create or forward a cancellation token.

/// Validates the request, parses `uri` and `position`, and delegates to the
/// provider's `ProvideReferences` with the raw `context` value.
///
/// # Errors
///
/// Returns an error string when validation fails, `uri` is not a valid URL,
/// `position` cannot be deserialised, the provider returns an error, or the
/// result cannot be serialised.
pub(in crate::Command::LanguageFeature) async fn ProvideReferencesImpl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing references for: {} at {:?}",

		uri,

		position
	);

	ValidateLanguageFeatureRequest("references", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::DTOPosition = M!(serde_json::from_value(position.clone()) |> Context("Failed to parse position"))?;

	// Context is passed as raw Value per trait signature
	InvokeProvider(application_handle, |provider| {
		async move {
			Ok(serde_json::to_value(
				provider
					.ProvideReferences(
						document_uri,

						position_dto,

						context.clone(),
					)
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

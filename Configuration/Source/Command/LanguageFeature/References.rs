//! # Mountain::Command::LanguageFeature::References: references command implementation
//!
//! ## Contract
//!
//! - `ProvideReferencesImpl(application_handle, uri, position, context) -> Result<Value, String>`:
//!   validates the request, parses `uri` and `position` as `Position::Struct`,
//!   and invokes `ProvideReferences` with the raw `context` value, returning
//!   the JSON-encoded result.
//! - Refuses invalid request parameters, an unparseable `uri`, a `position`
//!   that fails DTO deserialisation, provider errors and JSON serialisation
//!   errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse or validate `context`; it is forwarded as raw `Value`.
//! - Does not create or forward a cancellation token.

use Common::{
	Error::Common,
	LanguageFeature::{DTO::Position, Registry},
};
use serde_json::Value;
use tauri::{AppHandle, Wry};
use url::Url;

use super::{
	InvokeProvider::InvokeProvider,
	Validation::ValidateLanguageFeatureRequest,
};
use crate::dev_log;

/// Implementation of references command - called by the command wrapper in the
/// parent module.
pub(super) async fn ProvideReferencesImpl(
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

	let position_dto:Position::Struct = M!(serde_json::from_value(position.clone()) |> Context("Failed to parse position"))?;

	// Context is passed as raw Value per trait signature
	InvokeProvider(application_handle, |provider| {
		async move {
			let result = provider
				.ProvideReferences(document_uri, position_dto, context.clone())
				.await?;

			Ok(serde_json::to_value(result)?)
		}
	})
	.await
}

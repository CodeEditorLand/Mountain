//! # Mountain::Command::LanguageFeature::Definition: definition command implementation
//!
//! ## Contract
//!
//! - `ProvideDefinitionImpl(application_handle, uri, position) -> Result<Value, String>`:
//!   validates the request, parses `uri` and `position` as `Position::Struct`,
//!   and invokes the language-feature registry's `ProvideDefinition`,
//!   returning the JSON-encoded result.
//! - Refuses invalid request parameters, an unparseable `uri`, a `position`
//!   that fails DTO deserialisation, provider errors and JSON serialisation
//!   errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse or validate `position` beyond the `line` and `character`
//!   checks and the DTO deserialisation.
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

/// Implementation of definition command - called by the command wrapper in the
/// parent module.
pub(super) async fn ProvideDefinitionImpl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing definition for: {} at {:?}",
		uri,
		position
	);

	ValidateLanguageFeatureRequest("definition", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::Struct = M!(serde_json::from_value(position.clone()) |> Context("Failed to parse position"))?;

	InvokeProvider(application_handle, |provider| {
		async move {
			let result =
				provider.ProvideDefinition(document_uri, position_dto).await?;

			Ok(serde_json::to_value(result)?)
		}
	})
	.await
}

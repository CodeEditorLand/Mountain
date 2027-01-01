//! # LibraryMountain::Command::LanguageFeature::Providers::CodeActions: code-actions command implementation
//!
//! ## Contract
//!
//! - `ProvideCodeActionsImpl(application_handle, uri, position, context) ->
//!   Result<Value, String>`: validates the request, parses `uri`, and invokes
//!   the provider's `ProvideCodeActions` with the raw range-or-selection
//!   `position` and `context` JSON values, returning the JSON-encoded result.
//! - `MUST` return the provider result serialised as JSON.
//! - Refuses invalid request parameters, an unparseable `uri`, provider errors
//!   and JSON serialisation errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not parse or validate `position` or `context` beyond the `line` and
//!   `character` checks in `ValidateLanguageFeatureRequest`; both are forwarded
//!   as raw `Value`.
//! - Does not create or forward a cancellation token.

/// Validates the request, parses `uri`, and delegates to the provider's
/// `ProvideCodeActions` with the raw range-or-selection `position` and
/// `context` values.
///
/// # Errors
///
/// Returns an error string when validation fails, `uri` is not a valid URL,
/// the provider returns an error, or the result cannot be serialised.
pub(in crate::Command::LanguageFeature) async fn ProvideCodeActionsImpl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing code actions for: {} at {:?}",

		uri,

		position
	);

	ValidateLanguageFeatureRequest("code_actions", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	// Position is passed as RangeOrSelectionDTO (raw Value) per trait signature
	InvokeProvider(application_handle, |provider| {
		async move {
			Ok(serde_json::to_value(
				provider
					.ProvideCodeActions(
						document_uri,

						position.clone(),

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
	LanguageFeature::Registry::ContractRegistryTrait as _,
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

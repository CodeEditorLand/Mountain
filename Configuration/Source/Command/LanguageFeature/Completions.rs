//! # Mountain::Command::LanguageFeature::Completions
//!
//! ## What this is
//!
//! Completions implementation for the command wrapper: validates the request,
//! parses URI, position and context and invokes `ProvideCompletions` with a
//! `None` cancellation token.
//!
//! ## What it refuses
//!
//! - Invalid requests, URI, position or context parse failures: error strings.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::{
		DTO::{CompletionContext, Position},
		Registry,
	},
};
use serde_json::Value;
use tauri::{AppHandle, Wry};
use url::Url;

use super::{
	InvokeProvider::invoke_provider,
	Validation::validate_language_feature_request,
};
use crate::dev_log;

/// Implementation of completions command - called by the command wrapper in the
/// parent module.
pub(super) async fn provide_completions_impl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing completions for: {} at {:?}",
		uri,
		position
	);

	validate_language_feature_request("completions", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::Struct =
		serde_json::from_value(position.clone())
			.map_err(|error| format!("Failed to parse position: {}", error))?;

	let context_dto:CompletionContext::Struct =
		serde_json::from_value(context.clone())
			.map_err(|error| format!("Failed to parse context: {}", error))?;

	invoke_provider(application_handle, |provider| {
		async move {
			// Cancellation token currently not used, pass None
			let result = provider
				.ProvideCompletions(
					document_uri,
					position_dto,
					context_dto,
					None,
				)
				.await?;

			Ok(serde_json::to_value(result)?)
		}
	})
	.await
}

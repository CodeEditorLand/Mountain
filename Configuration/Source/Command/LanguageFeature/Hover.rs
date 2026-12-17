//! # Mountain::Command::LanguageFeature::Hover
//!
//! ## What this is
//!
//! Hover-information implementation for the command wrapper: validates the
//! request, parses the URI and position and invokes the language-feature
//! registry's `ProvideHover`.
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
	InvokeProvider::InvokeProvider,
	Validation::ValidateLanguageFeatureRequest,
};
use crate::dev_log;

/// Implementation of hover command - called by the command wrapper in the
/// parent module.
pub(super) async fn ProvideHoverImpl(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"[Language Feature] Providing hover for: {} at {:?}",
		uri,
		position
	);

	ValidateLanguageFeatureRequest("hover", &uri, &position)?;

	let document_uri = Url::parse(&uri).map_err(|error| error.to_string())?;

	let position_dto:Position::Struct =
		serde_json::from_value(position.clone())
			.map_err(|error| format!("Failed to parse position: {}", error))?;

	InvokeProvider(application_handle, |provider| {
		async move {
			let result =
				provider.ProvideHover(document_uri, position_dto).await?;

			Ok(serde_json::to_value(result)?)
		}
	})
	.await
}

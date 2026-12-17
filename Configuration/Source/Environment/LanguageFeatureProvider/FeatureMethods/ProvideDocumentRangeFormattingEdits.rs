//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideDocumentRangeFormattingEdits
//!
//! ## What this is
//!
//! Provides range formatting edits by invoking the matching
//! `DocumentRangeFormatting` provider with `[handle, tagged URI, range, options]`
//! and deserialising the reply into `Vec<TextEdit::Struct>`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: `Ok(None)`; deserialisation
//!   failures: `Common::Enum::SerializationError`.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::DTO::{ProviderType, TextEdit},
};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::DocumentRangeFormatting,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				environment,
				&registration,
				vec![
					json!(registration.Handle),
					json!({ "external": document_uri.to_string(), "$mid": 1 }),
					range_dto,
					options_dto,
				],
			)
			.await?;

			if response.is_null() {
				Ok(None)
			} else {
				serde_json::from_value(response).map_err(|error| {
					Common::Enum::SerializationError {
						Description:format!(
							"Failed to deserialize Vec<TextEdit::Struct>: {}",
							error
						),
					}
				})
			}
		},

		None => Ok(None),
	}
}

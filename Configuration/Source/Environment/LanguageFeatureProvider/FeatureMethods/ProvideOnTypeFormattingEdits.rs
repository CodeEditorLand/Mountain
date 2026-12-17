//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideOnTypeFormattingEdits
//!
//! ## What this is
//!
//! Provides on-type formatting edits (triggered by a typed character) by
//! invoking the matching `OnTypeFormatting` provider with `[handle, tagged URI,
//! position, character, options]` and deserialising into
//! `Vec<TextEdit::Struct>`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: `Ok(None)`; deserialisation
//!   failures: `Common::Enum::SerializationError`.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::DTO::{Position, ProviderType, TextEdit},
};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	character:String,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::OnTypeFormatting,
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
					json!(position_dto),
					json!(character),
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

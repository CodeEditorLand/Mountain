//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideCompletions
//!
//! ## What this is
//!
//! Provides completion items at a document position by invoking the matching
//! `Completion` provider with `[handle, tagged URI, position, context,
//! cancellation token]` and deserialising into `CompletionList::Struct`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: `Ok(None)`; deserialisation
//!   failures: `Common::Enum::SerializationError`.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::DTO::{
		CompletionContext,
		CompletionList,
		Position,
		ProviderType,
	},
};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:CompletionContext::Struct,

	cancellation_token_value:Option<Value>,
) -> Result<Option<CompletionList::Struct>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::Completion,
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
					json!(context_dto),
					cancellation_token_value.unwrap_or_else(|| json!(null)),
				],
			)
			.await?;

			if response.is_null() {
				Ok(None)
			} else {
				serde_json::from_value(response).map_err(|error| {
					Common::Enum::SerializationError {
						Description:format!(
							"Failed to deserialize CompletionList::Struct: {}",
							error
						),
					}
				})
			}
		},

		None => Ok(None),
	}
}

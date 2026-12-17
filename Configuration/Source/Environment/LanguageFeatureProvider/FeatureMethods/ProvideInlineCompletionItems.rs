//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideInlineCompletionItems
//!
//! ## What this is
//!
//! Provides inline completion (ghost-text) items for a document position via
//! `$provideInlineCompletionItems` (the extHostTypes method name used by
//! Copilot, Roo Code, Continue, etc.) with `[handle, tagged URI, {line,
//! character}, context]`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: returns `Ok(None)`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:CommonLibrary::LanguageFeature::DTO::Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::InlineCompletion,
	)
	.await?;

	match provider {
		Some(registration) => {
			// `$provideInlineCompletionItems` method name follows the
			// extHostTypes pattern used by Copilot / Roo Code.
			let response = super::InvokeProviderMethod::Fn(
				environment,

				&registration,

				"$provideInlineCompletionItems",

				vec![
					json!(registration.Handle),

					json!({ "external": document_uri.to_string(), "$mid": 1 }),

					json!({ "line": position_dto.LineNumber, "character": position_dto.Column }),

					context_dto,
				],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

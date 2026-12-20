//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideInlineCompletionItems: provides inline completion items at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `InlineCompletion` provider and invokes `InvokeProviderMethod::Fn` with
//!   the fixed `$provideInlineCompletionItems` method and `[handle, tagged URI,
//!   {"line": line, "character": column}, context]`.
//! - `MUST` send the position as `line`/`character` keys, not the `Position`
//!   struct shape.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or reply; both are forwarded or returned
//!   as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

/// Provides inline completion items for the given position through the matching
/// `InlineCompletion` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Common::LanguageFeature::DTO::Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		&document_uri,
		ProviderType::Enum::InlineCompletion,
	)
	.await?;

	match provider {
		Some(registration) => {
			// `$provideInlineCompletionItems` method name follows the
			// extHostTypes pattern used by Copilot / Roo Code.
			let response = super::InvokeProviderMethod::Fn(
				Environment,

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

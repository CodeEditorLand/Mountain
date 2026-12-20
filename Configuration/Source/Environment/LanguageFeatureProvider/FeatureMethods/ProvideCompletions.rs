//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideCompletions: provides completion items at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>,
//!   <CancellationToken>) -> Result<Option<CompletionList::Struct>,
//!   Error_Common::Enum>`: finds the matching `Completion` provider and invokes
//!   `InvokeProvider::Fn` with `[handle, tagged URI, position, context,
//!   cancellation token]`, then deserialises a non-null reply into
//!   `CompletionList::Struct`.
//! - `MUST` send a `None` cancellation token as JSON `null`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into `CompletionList::Struct`
//!   with `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate completion fields beyond deserialisation into
//!   `CompletionList::Struct`.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{
		CompletionContext,
		CompletionList,
		Position,
		ProviderType,
	},
};

use serde_json::{Value, json};

use url::Url;

/// Provides completion items for the given position through the matching
/// `Completion` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `CompletionList::Struct`; propagates provider-lookup
/// and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:CompletionContext::Struct,

	cancellation_token_value:Option<Value>,
) -> Result<Option<CompletionList::Struct>, Error_Common::Enum> {

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,

		&document_uri,

		ProviderType::Enum::Completion,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				Environment,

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
					Error_Common::Enum::SerializationError {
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

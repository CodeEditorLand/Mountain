//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideReferences: provides reference locations at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Vec<Location::Struct>>, Error_Common::Enum>`: finds the
//!   matching `References` provider and invokes `InvokeProvider::Fn` with
//!   `[handle, tagged URI, position, context]`, then deserialises a non-null
//!   reply into `Vec<Location::Struct>`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into `Vec<Location::Struct>`
//!   with `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or locations beyond deserialisation into
//!   `Vec<Location::Struct>`.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Location, Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

/// Finds reference locations for the given position through the matching
/// `References` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `Vec<Location::Struct>`; propagates provider-lookup and
/// forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,

		&document_uri,

		ProviderType::Enum::References,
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

					context_dto,
				],
			)
			.await?;

			if response.is_null() {
				Ok(None)
			} else {
				serde_json::from_value(response).map_err(|error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"Failed to deserialize Vec<Location::Struct>: {}",

							error
						),
					}
				})
			}
		},

		None => Ok(None),
	}
}

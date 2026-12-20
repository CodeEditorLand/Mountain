//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideOnTypeFormattingEdits: provides on-type formatting edits
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Character>, <Options>) ->
//!   Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum>`: finds the
//!   matching `OnTypeFormatting` provider and invokes `InvokeProvider::Fn` with
//!   `[handle, tagged URI, position, character, options]`, then deserialises a
//!   non-null reply into `Vec<TextEdit::Struct>`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into `Vec<TextEdit::Struct>`
//!   with `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the trigger character, options or edits beyond
//!   deserialisation into `Vec<TextEdit::Struct>`.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType, TextEdit},
};

use serde_json::{Value, json};

use url::Url;

/// Provides on-type formatting edits through the matching `OnTypeFormatting`
/// provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `Vec<TextEdit::Struct>`; propagates provider-lookup and
/// forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	character:String,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,

		&document_uri,

		ProviderType::Enum::OnTypeFormatting,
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

					json!(character),

					options_dto,
				],
			)
			.await?;

			if response.is_null() {
				Ok(None)
			} else {
				serde_json::from_value(response).map_err(|error| {
					Error_Common::Enum::SerializationError {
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

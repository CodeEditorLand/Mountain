//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideDocumentRangeFormattingEdits: provides range formatting edits
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Range>, <Options>) ->
//!   Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::Enum>`: finds the
//!   matching `DocumentRangeFormatting` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI, one-based
//!   range, options]`, then maps a non-null extHost TextEdit DTO reply (`range`
//!   plus `text`/`newText`) into `Vec<TextEdit::DTOTextEdit>` through
//!   `Wire::TextEdits`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into `Vec<TextEdit::DTOTextEdit>`
//!   with `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the range, options or edits beyond deserialisation into
//!   `Vec<TextEdit::DTOTextEdit>`.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides range formatting edits through the matching
/// `DocumentRangeFormatting` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `Vec<TextEdit::DTOTextEdit>`; propagates provider-lookup and
/// forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon> {

	let Some(response) = super::super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::DocumentRangeFormatting,

		&document_uri,

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::Range::Fn(&range_dto),

			options_dto,
		],
	)
	.await?
	else {
		return Ok(None);
	};

	super::super::super::super::Wire::TextEdits::Fn(&response)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::SerializationError {
				Description:"Failed to map extHost TextEdit DTOs into \
			 Vec<TextEdit::DTOTextEdit>"
					.to_string(),
			}
		})
		.map(Some)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{ProviderType, TextEdit},
};

use serde_json::{Value, json};

use url::Url;

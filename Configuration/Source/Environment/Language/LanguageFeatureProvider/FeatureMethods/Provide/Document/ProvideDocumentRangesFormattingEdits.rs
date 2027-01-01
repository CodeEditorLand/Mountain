//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideDocumentRangesFormattingEdits: provides multi-range formatting edits
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Ranges>, <Options>) ->
//!   Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::Enum>`: finds the
//!   matching `DocumentRangeFormatting` provider (the same registration that
//!   serves single-range formatting) and invokes the exact
//!   `ExtHostLanguageFeaturesShape` method
//!   `$provideDocumentRangesFormattingEdits` through `Forward::Request_Method`
//!   with `[handle, tagged URI, one-based ranges, options]`, then maps a
//!   non-null extHost TextEdit DTO reply (`range` plus `text`/`newText`) into
//!   `Vec<TextEdit::DTOTextEdit>` through `Wire::TextEdits`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into
//!   `Vec<TextEdit::DTOTextEdit>` with `Error_Common::Enum::SerializationError`
//!   (mechanism: `ok_or_else`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the ranges, options or edits beyond deserialisation into
//!   `Vec<TextEdit::DTOTextEdit>`.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides multi-range formatting edits through the matching
/// `DocumentRangeFormatting` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `Vec<TextEdit::DTOTextEdit>`; propagates
/// provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: Url,

	ranges_dto: Value,

	options_dto: Value,
) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon> {
	let Some(response) =
		super::super::super::super::Forward::Request_Method::Fn(
			Environment,
			ProviderType::DTOProviderType::DocumentRangeFormatting,
			&document_uri,
			"$provideDocumentRangesFormattingEdits",
			vec![
				json!({ "external": document_uri.to_string(), "$mid": 1 }),
				super::super::super::super::Wire::Ranges::Fn(&ranges_dto),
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
				Description: "Failed to map extHost TextEdit DTOs into \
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

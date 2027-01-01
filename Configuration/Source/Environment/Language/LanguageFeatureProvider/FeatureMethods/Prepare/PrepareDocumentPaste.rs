//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Prepare::PrepareDocumentPaste: prepares a document paste operation
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Ranges>, <DataTransfer>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `DocumentPasteEdit` provider and invokes the exact
//!   `ExtHostLanguageFeaturesShape` method `$prepareDocumentPaste` through
//!   `Forward::Request_Method` with `[handle, tagged URI, one-based ranges,
//!   dataTransfer]`; the ranges are normalised through `Wire::Ranges`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the ranges or the data-transfer reply; the sidecar JSON
//!   value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Prepares a paste operation for the given ranges through the matching
/// `DocumentPasteEdit` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	ranges_dto:Value,

	data_transfer_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::Forward::Request_Method::Fn(
		Environment,

		ProviderType::DTOProviderType::DocumentPasteEdit,

		&document_uri,

		"$prepareDocumentPaste",

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::Wire::Ranges::Fn(&ranges_dto),

			data_transfer_dto,
		],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

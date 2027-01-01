//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideMultiDocumentHighlights: provides multi-document highlights at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <OtherDocuments>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `MultiDocumentHighlight` provider and invokes the exact
//!   `ExtHostLanguageFeaturesShape` method `$provideMultiDocumentHighlights`
//!   through `Forward::Request_Method` with `[handle, tagged URI, position,
//!   other document URIs]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the other-document URI list or the reply; the sidecar
//!   JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.
//! - Passes `OtherDocuments` through unchanged: the Cocoon reverse route
//!   normalises each entry (string, `{ external }` or URI components) with
//!   `NormalizeURI`.

/// Provides multi-document highlights for the given position through the
/// matching `MultiDocumentHighlight` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,

	other_documents_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Forward::Request_Method::Fn(
		Environment,

		ProviderType::DTOProviderType::MultiDocumentHighlight,

		&document_uri,

		"$provideMultiDocumentHighlights",

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::Position::Fn(&position_dto),

			other_documents_dto,
		],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

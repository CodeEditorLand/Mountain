//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideFoldingRanges: provides folding ranges for a document
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `FoldingRange` provider and
//!   invokes `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the reply; the sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides folding ranges for the document through the matching
/// `FoldingRange` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::FoldingRange,

		&document_uri,

		vec![json!({ "external": document_uri.to_string(), "$mid": 1 })],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

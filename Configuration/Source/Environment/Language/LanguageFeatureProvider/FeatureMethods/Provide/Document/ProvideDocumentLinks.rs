//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideDocumentLinks: provides document links for a document
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `DocumentLink` provider and
//!   invokes `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI]`.
//! - `MUST` record the reply's `cacheId` in the resolve lifecycle and annotate
//!   the reply (`_providerHandle` on the reply object and each link) so
//!   `$resolveDocumentLink`/`$releaseDocumentLinks` can be routed by provider
//!   handle (mechanism: `Resolve::RecordAndAnnotate`).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the reply; the sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides document links for the document through the matching
/// `DocumentLink` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let (Handle, Response) =
		super::super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::DocumentLink,

			&document_uri,

			vec![json!({ "external": document_uri.to_string(), "$mid": 1 })],
		)
		.await?;

	Ok(Response.map(|Reply| {
		super::super::super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::DocumentLink,

			Handle,

			Reply,
		)
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

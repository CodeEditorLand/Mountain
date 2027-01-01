//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideCodeLenses: provides code lenses for a document
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `CodeLens` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI]`.
//! - `MUST` record the reply's `cacheId` in the resolve lifecycle and annotate
//!   the reply (`_providerHandle` on the reply object and each lens) so
//!   `$resolveCodeLens`/`$releaseCodeLenses` can be routed by provider handle
//!   (mechanism: `Resolve::RecordAndAnnotate`).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the reply; the sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides code lenses for the document through the matching `CodeLens`
/// provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let (Handle, Response) =
		super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::CodeLens,

			&document_uri,

			vec![json!({ "external": document_uri.to_string(), "$mid": 1 })],
		)
		.await?;

	Ok(Response.map(|Reply| {
		super::super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::CodeLens,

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

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideSignatureHelp: provides signature help at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `SignatureHelp` provider and invokes `InvokeProvider::Dispatch::Fn::Fn`
//!   with `[handle, tagged URI, position, context]`.
//! - `MUST` record the reply's `id` in the resolve lifecycle and annotate the
//!   reply with `_providerHandle` so Sky's signature-help `dispose` can send
//!   `$releaseSignatureHelp` to the exact provider (mechanism:
//!   `Resolve::RecordAndAnnotate`).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or reply; the sidecar JSON value is returned
//!   as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides signature help for the given position through the matching
/// `SignatureHelp` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let (Handle, Response) =
		super::super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::SignatureHelp,

			&document_uri,

			vec![
				json!({ "external": document_uri.to_string(), "$mid": 1 }),

				super::super::super::super::Wire::Position::Fn(&position_dto),

				context_dto,
			],
		)
		.await?;

	Ok(Response.map(|Reply| {
		super::super::super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::SignatureHelp,

			Handle,

			Reply,
		)
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

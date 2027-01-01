//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideSemanticTokensFull: provides full-document semantic tokens
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <PreviousResultID: Option<String>>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `SemanticTokens` provider and invokes `InvokeProvider::Dispatch::Fn::Fn`
//!   with `[handle, tagged URI, previousResultId]`, where a `Some` string is
//!   the extHost adapter result id threaded from Sky/Mountain and `None`
//!   becomes the numeric `0` (no previous result) so the compiled extHost
//!   `$provideDocumentSemanticTokens(handle, resource, previousResultId:
//!   number, token)` keeps its positional shape. Then it records the reply's
//!   `id` (the extHost semantic-token result id) in the lifecycle and annotates
//!   the reply with `_providerHandle` so Sky's `releaseDocumentSemanticTokens`
//!   can forward `$releaseDocumentSemanticTokens` with the provider handle and
//!   result id (mechanism: `Resolve::RecordAndAnnotate`). The reply's token
//!   data is then re-encoded from the provider's legend into the canonical
//!   legend and `_legend` is added (`Metadata::NormalizeSemanticTokenReply`).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the token array or reply; the decoded `{ id, type, data
//!   | deltas }` sidecar JSON value is returned with `_providerHandle` and
//!   `_legend` added. Custom token types outside the canonical legend fall back
//!   to `variable`.
//! - Does not verify the previous result id against the last returned result id
//!   here: Sky's per-document semantic-token cache enforces that invariant and
//!   only sends a matching id. The extHost adapter keys its previous results by
//!   the numeric DTO id, so the string is forwarded unchanged and Cocoon's
//!   reverse route coerces it.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides full-document semantic tokens through the matching
/// `SemanticTokens` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	previous_result_id:Option<String>,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let PreviousResult = match previous_result_id.as_deref() {
		Some(Text) if !Text.is_empty() => json!(Text),

		_ => json!(0),
	};

	let (Handle, Response) =
		super::super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::SemanticTokens,

			&document_uri,

			vec![
				json!({ "external": document_uri.to_string(), "$mid": 1 }),

				PreviousResult,
			],
		)
		.await?;

	Ok(Response.map(|Reply| {
		let Annotated = super::super::super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::SemanticTokens,

			Handle,

			Reply,
		);

		crate::Environment::LanguageFeatureProvider::Metadata::Reply::NormalizeSemanticTokenReply::Fn(
			Environment,

			Handle,

			Annotated,
		)
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

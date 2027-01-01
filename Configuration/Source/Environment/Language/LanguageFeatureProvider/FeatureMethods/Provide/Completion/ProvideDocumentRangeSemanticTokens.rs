//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideDocumentRangeSemanticTokens: provides range semantic tokens
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Range>, <PreviousResultID:
//!   Option<String>>) -> Result<Option<Value>, Error_Common::Enum>`: finds the
//!   matching `DocumentRangeSemanticTokens` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI, range]`,
//!   then annotates the reply with `_providerHandle` and re-encodes token data
//!   into the canonical legend with `_legend` added
//!   (`Metadata::NormalizeSemanticTokenReply`). The extHost range adapter
//!   always encodes result id `0` and exposes no release callback, so no
//!   lifecycle session is recorded for range tokens. `PreviousResultID` is
//!   accepted for the renderer's per-document-range cache invariant but is not
//!   forwarded: the compiled extHost
//!   `$provideDocumentRangeSemanticTokens(handle, resource, range, token)`
//!   takes no previous result id (only the full-document method does).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the token array or reply; the decoded `{ id, type, data
//!   }` sidecar JSON value is returned with `_providerHandle` and `_legend`
//!   added. Custom token types outside the canonical legend fall back to
//!   `variable`.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides range semantic tokens through the matching
/// `DocumentRangeSemanticTokens` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	previous_result_id:Option<String>,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	// The compiled extHost range method has no previous-result-id argument;
	// the renderer's cached id is bookkeeping for Sky's per-range state only.
	let _ = previous_result_id;

	let (Handle, Response) =
		super::super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::DocumentRangeSemanticTokens,

			&document_uri,

			vec![
				json!({ "external": document_uri.to_string(), "$mid": 1 }),

				super::super::super::super::Wire::Range::Fn(&range_dto),
			],
		)
		.await?;

	Ok(Response.map(|Reply| match Handle {
		Some(Handle) => {
			crate::Environment::LanguageFeatureProvider::Metadata::Reply::NormalizeSemanticTokenReply::Fn(
				Environment,

				Some(Handle),

				super::super::super::super::Resolve::Annotate::Fn(Handle, Reply),
			)
		},

		None => crate::Environment::LanguageFeatureProvider::Metadata::Reply::NormalizeSemanticTokenReply::Fn(
			Environment,

			None,

			Reply,
		),
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

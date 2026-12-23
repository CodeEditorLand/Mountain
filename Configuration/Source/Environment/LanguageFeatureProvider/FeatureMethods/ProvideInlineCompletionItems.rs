//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideInlineCompletionItems: provides inline completion items at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `InlineCompletion` provider and invokes `InvokeProviderMethod::Fn` with
//!   the exact `$provideInlineCompletions` method and `[handle, tagged URI,
//!   one-based position, context]`.
//! - `MUST` send the position through `Wire::Position` (one-based
//!   `{lineNumber, column}`) and normalise the context's
//!   `selectedSuggestionInfo.range` through `Wire::Context`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or reply; both are forwarded or returned
//!   as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

/// Provides inline completion items for the given position through the matching
/// `InlineCompletion` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Common::LanguageFeature::DTO::Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	// `$provideInlineCompletions` is the exact
	// `ExtHostLanguageFeaturesShape` method name.
	super::Forward::Request_Method(
		Environment,
		ProviderType::Enum::InlineCompletion,
		&document_uri,
		"$provideInlineCompletions",
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::Wire::Position(&position_dto),
			super::Wire::Context(&context_dto),
		],
	)
	.await
}

//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideInlineValues: provides inline values for a viewport range
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Range>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `InlineValues` provider and invokes `InvokeProvider::Fn` with `[handle,
//!   tagged URI, range, context]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the inline-value array or reply; the sidecar JSON value
//!   is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

/// Provides inline values for the given viewport range through the matching
/// `InlineValues` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	super::Forward::Request(
		Environment,
		ProviderType::Enum::InlineValues,
		&document_uri,
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::Wire::Range(&range_dto),
			super::Wire::Context(&context_dto),
		],
	)
	.await
}

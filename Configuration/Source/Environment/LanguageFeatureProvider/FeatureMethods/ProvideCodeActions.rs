//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideCodeActions: provides code actions for a range or selection
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <RangeOrSelection>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `CodeAction` provider and invokes `InvokeProvider::Fn` with `[handle,
//!   tagged URI, range or selection, context]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the range, context or reply; values are forwarded and
//!   returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use url::Url;

/// Provides code actions for the given range or selection through the matching
/// `CodeAction` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_or_selection_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	super::Forward::Request(
		Environment,
		ProviderType::Enum::CodeAction,
		&document_uri,
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::Wire::Range(&range_or_selection_dto),
			context_dto,
		],
	)
	.await
}

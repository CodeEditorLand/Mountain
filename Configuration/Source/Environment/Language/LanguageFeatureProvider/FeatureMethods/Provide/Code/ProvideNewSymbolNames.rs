//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideNewSymbolNames: provides new symbol names for a range
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Range>, <TriggerKind>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `NewSymbolNames` provider and invokes `InvokeProvider::Dispatch::Fn::Fn`
//!   with `[handle, tagged URI, range, triggerKind]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the symbol-name array or reply; the sidecar JSON value
//!   is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides new symbol names for the given range through the matching
/// `NewSymbolNames` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	trigger_kind_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::NewSymbolNames,

		&document_uri,

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::Wire::Range::Fn(&range_dto),

			trigger_kind_dto,
		],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

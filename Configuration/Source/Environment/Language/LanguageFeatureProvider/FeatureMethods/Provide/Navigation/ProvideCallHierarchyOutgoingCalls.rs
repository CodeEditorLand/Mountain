//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation::ProvideCallHierarchyOutgoingCalls: lists outgoing calls for a call hierarchy item
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Item>) -> Result<Option<Value>, Error_Common::Enum>`:
//!   resolves the `CallHierarchy` provider from the item's `handle` (falling
//!   back to its `uri`/`resource`) and invokes the exact
//!   `ExtHostLanguageFeaturesShape` method `$provideCallHierarchyOutgoingCalls`
//!   with `[handle, sessionId, itemId]`.
//! - Refuses a missing session/item id, provider or `null` reply by returning
//!   `Ok(None)` (mechanism: `Hierarchy::Request` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not verify that `<Item>` belongs to the resolved document; the
//!   extHost handle wins over the URI lookup.
//! - Does not validate the reply; the sidecar JSON value is returned as-is.

/// Lists outgoing calls for a call-hierarchy item through its owning
/// `CallHierarchy` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Hierarchy::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::CallHierarchy,

		&item_dto,

		"$provideCallHierarchyOutgoingCalls",
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::Value;

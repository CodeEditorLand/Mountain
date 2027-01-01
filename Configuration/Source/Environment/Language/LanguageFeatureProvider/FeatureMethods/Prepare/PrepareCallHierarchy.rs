//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Prepare::PrepareCallHierarchy: prepares a call hierarchy root
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `CallHierarchy` provider and
//!   invokes the exact `ExtHostLanguageFeaturesShape` method
//!   `$prepareCallHierarchy` via `InvokeProviderMethod::Fn` with `[handle,
//!   tagged URI, one-based position]`, then annotates the returned items with
//!   `_providerHandle` and records each item's `_sessionId` in the lifecycle
//!   (mechanism: `Resolve::RecordAndAnnotate`) so Sky can route
//!   incoming/outgoing traversal and `$releaseCallHierarchy` by handle.
//! - `MUST` send the position as the one-based `{lineNumber, column}` extHost
//!   wire shape (`Wire::Position`), not the zero-based `Position::DTOPosition`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the returned item shape; the sidecar JSON array is
//!   returned with `_providerHandle` added to every item.
//! - Does not distinguish an absent provider from a `null` reply.

/// Prepares the call-hierarchy root item at the given position through
/// `$prepareCallHierarchy`.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let (Handle, Response) =
		super::super::Forward::Request_Method_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::CallHierarchy,

			&document_uri,

			"$prepareCallHierarchy",

			vec![
				json!({ "$mid": 1, "external": document_uri.to_string() }),

				super::super::Wire::Position::Fn(&position_dto),
			],
		)
		.await?;

	Ok(Response.map(|Reply| {
		super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::CallHierarchy,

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

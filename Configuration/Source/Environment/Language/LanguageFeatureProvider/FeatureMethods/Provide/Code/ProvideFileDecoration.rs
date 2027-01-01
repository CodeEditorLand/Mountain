//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideFileDecoration: provides file decoration for a resource URI
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ResourceURI>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `FileDecoration` provider for the
//!   resource URI and invokes `InvokeProviderMethod::Fn` with
//!   `INVOCATION_METHOD` (`$provideFileDecoration`) and `[handle, tagged URI]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//! - `INVOCATION_METHOD` is the relay-level reverse wire the generated
//!   transport manifest declares as `Reverse/$provideFileDecoration/Request`
//!   (Cocoon maps it onto `ExtHostDecorations.$provideDecorations`);
//!   `REGISTRATION_WIRE` is the camelCase provider-boundary registration wire
//!   for `FileDecoration`. Both constants are shared with the
//!   `ReactorProviders` catalog so the handler call and the catalog's
//!   relay-derived `FileDecoration` kind cannot drift.
//!
//! ## Limits
//!
//! - Does not validate the decoration fields (badge, tooltip, colour); the
//!   sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Relay-level reverse wire the file-decoration provider is invoked under.
pub(crate) const INVOCATION_METHOD:&str = "$provideFileDecoration";

/// CamelCase provider-boundary registration wire for `FileDecoration`.
pub(crate) const REGISTRATION_WIRE:&str = "registerFileDecorationProvider";

/// Provides file decoration for the resource URI through the matching
/// `FileDecoration` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	resource_uri:Url,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::Forward::Request_Method::Fn(
		Environment,

		ProviderType::DTOProviderType::FileDecoration,

		&resource_uri,

		INVOCATION_METHOD,

		vec![json!({ "external": resource_uri.to_string(), "$mid": 1 })],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

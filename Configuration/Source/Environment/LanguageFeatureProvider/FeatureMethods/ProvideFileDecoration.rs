//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideFileDecoration: provides file decoration for a resource URI
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <ResourceURI>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `FileDecoration` provider for the
//!   resource URI and invokes `InvokeProviderMethod::Fn` with
//!   `$provideFileDecoration` and `[handle, tagged URI]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the decoration fields (badge, tooltip, colour); the
//!   sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;

/// Provides file decoration for the resource URI through the matching
/// `FileDecoration` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	resource_uri:Url,
) -> Result<Option<Value>, Error_Common::Enum> {

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,

		&resource_uri,

		ProviderType::Enum::FileDecoration,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProviderMethod::Fn(
				Environment,

				&registration,

				"$provideFileDecoration",

				vec![
					json!(registration.Handle),

					json!({ "external": resource_uri.to_string(), "$mid": 1 }),
				],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

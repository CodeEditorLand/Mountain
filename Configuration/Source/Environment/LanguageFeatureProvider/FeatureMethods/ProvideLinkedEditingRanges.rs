//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideLinkedEditingRanges: provides linked editing ranges at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `LinkedEditingRange` provider and
//!   invokes `InvokeProvider::Fn` with `[handle, tagged URI, position]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the reply; the sidecar JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

/// Provides linked editing ranges for the given position through the matching
/// `LinkedEditingRange` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,

		&document_uri,

		ProviderType::Enum::LinkedEditingRange,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				Environment,

				&registration,

				vec![
					json!(registration.Handle),

					json!({ "external": document_uri.to_string(), "$mid": 1 }),

					json!(position_dto),
				],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

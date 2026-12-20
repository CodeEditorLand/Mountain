//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::PrepareRename: prepares a rename at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `Rename` provider and invokes it
//!   via `InvokeProviderMethod::Fn` with the exact
//!   `ExtHostLanguageFeaturesShape` method `$resolveRenameLocation` and
//!   `[handle, tagged URI, position]` to obtain its prepare-rename reply.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not check the placeholder range or renameability itself; the reply is
//!   returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

/// Prepares a rename at the given position by invoking the matching `Rename`
/// provider.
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

		ProviderType::Enum::Rename,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProviderMethod::Fn(
				Environment,

				&registration,

				"$resolveRenameLocation",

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

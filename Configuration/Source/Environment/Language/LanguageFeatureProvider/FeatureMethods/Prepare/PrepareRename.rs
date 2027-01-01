//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Prepare::PrepareRename: prepares a rename at a position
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

/// Prepares a rename at the given position by invoking the matching `Rename`
/// provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::Forward::Request_Method::Fn(
		Environment,

		ProviderType::DTOProviderType::Rename,

		&document_uri,

		"$resolveRenameLocation",

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::Wire::Position::Fn(&position_dto),
		],
	)
	.await
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation::ProvideRenameEdits: provides workspace edits for renaming a symbol
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <NewName>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching `Rename`
//!   provider and invokes `InvokeProvider::Dispatch::Fn::Fn` with `[handle,
//!   tagged URI, position, new name]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the new name or the returned workspace edit; the sidecar
//!   JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides workspace edits for renaming a symbol through the matching `Rename`
/// provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,

	new_name:String,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::Rename,

		&document_uri,

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::Position::Fn(&position_dto),

			json!(new_name),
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

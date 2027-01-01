//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Code::ProvideStructuralDiff: provides a structural diff between two documents
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <OriginalURI>, <OriginalVersion>, <ModifiedURI>,
//!   <ModifiedVersion>, <Context>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `StructuralDiff` provider for
//!   `<ModifiedURI>` and invokes `InvokeProvider::Dispatch::Fn::Fn` with
//!   `[handle, tagged original URI, original version, tagged modified URI,
//!   modified version, context]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the diff result or reply; the sidecar JSON value is
//!   returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.
//! - Matches the provider selector against the modified document only,
//!   mirroring VS Code's `structuralDiffProvider.ordered(modifiedModel)`.

/// Provides a structural diff between the original and modified documents
/// through the matching `StructuralDiff` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	original_uri:Url,

	original_version_dto:Value,

	modified_uri:Url,

	modified_version_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::StructuralDiff,

		&modified_uri,

		vec![
			json!({ "external": original_uri.to_string(), "$mid": 1 }),

			original_version_dto,

			json!({ "external": modified_uri.to_string(), "$mid": 1 }),

			modified_version_dto,

			context_dto,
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

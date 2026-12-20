//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::PrepareTypeHierarchy: prepares a type hierarchy root
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `TypeHierarchy` provider and
//!   invokes `$prepareTypeHierarchyItems` via `InvokeProviderMethod::Fn` with
//!   `[handle, tagged URI, {"Character": column, "Line": line}]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the returned item shape; the sidecar JSON value is
//!   returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

/// Prepares the type-hierarchy root item at the given position through
/// `$prepareTypeHierarchyItems`.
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
		ProviderType::Enum::TypeHierarchy,
	)
	.await?;

	match provider {
		Some(registration) => {
			let uri_json =
				json!({ "$mid": 1, "external": document_uri.to_string() });

			let pos_json = json!({ "Character": position_dto.Column, "Line": position_dto.LineNumber });

			let response = super::InvokeProviderMethod::Fn(
				Environment,
				&registration,
				"$prepareTypeHierarchyItems",
				vec![json!(registration.Handle), uri_json, pos_json],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

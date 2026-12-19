//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideTypeHierarchySupertypes: lists supertypes for a type hierarchy item
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Item>) -> Result<Option<Value>, Common::Enum>`: reads the
//!   item's `uri` string, resolves it as a `Url` (falling back to
//!   `file:///unknown`), finds the matching `TypeHierarchy` provider for that
//!   URI and invokes `InvokeProvider::Fn` with `[handle, item]`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Common::Enum)` (mechanism: `?`).
//!
//! ## Limits
//!
//! - Does not verify that `<Item>` belongs to the resolved document.
//! - The parse-failure `Ok(None)` branch is unreachable: the `file:///unknown`
//!   fallback always parses.
//! - Does not validate the reply; the sidecar JSON value is returned as-is.

use Common::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::{Value, json};
use url::Url;

/// Lists supertypes for a type-hierarchy item through its owning
/// `TypeHierarchy` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	// Type hierarchy uses the item's URI to find the provider
	let uri_str = M!(item_dto |> Key("uri") |> Texted |> Or(""));

	let document_uri = M!(Let_Some(
		Url::parse(uri_str).ok().or_else(|| Url::parse("file:///unknown").ok()),
		document_uri,
		{
			return Ok(None);
		}
	));

	let provider = super::super::ProviderLookup::GetMatchingProvider(
		Environment,
		&document_uri,
		ProviderType::Enum::TypeHierarchy,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				Environment,
				&registration,
				vec![json!(registration.Handle), item_dto],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

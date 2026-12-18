//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideTypeHierarchySupertypes
//!
//! ## What this is
//!
//! Provides type-hierarchy supertypes for an item by invoking the matching
//! `TypeHierarchy` provider, resolved from the item's `uri` field (falling back
//! to `file:///unknown`).
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: returns `Ok(None)`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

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
		environment,
		&document_uri,
		ProviderType::Enum::TypeHierarchy,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				environment,
				&registration,
				vec![json!(registration.Handle), item_dto],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

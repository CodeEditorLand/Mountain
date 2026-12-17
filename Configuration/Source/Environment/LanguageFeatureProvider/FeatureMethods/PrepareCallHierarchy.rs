//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::PrepareCallHierarchy
//!
//! ## What this is
//!
//! Prepares a call hierarchy: establishes the root `CallHierarchyItem` at the
//! given document position via `$prepareCallHierarchyItems` with `[handle,
//! tagged URI, {Line, Character}]`; without this step the incoming/outgoing
//! calls views stay empty.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: returns `Ok(None)`.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::CallHierarchy,
	)
	.await?;

	match provider {
		Some(registration) => {
			let uri_json =
				json!({ "external": document_uri.to_string(), "$mid": 1 });

			let pos_json = json!({ "Line": position_dto.LineNumber, "Character": position_dto.Column });

			let response = super::InvokeProviderMethod::Fn(
				environment,
				&registration,
				"$prepareCallHierarchyItems",
				vec![json!(registration.Handle), uri_json, pos_json],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

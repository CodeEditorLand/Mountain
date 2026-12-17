//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideHover
//!
//! ## What this is
//!
//! Provides hover information for a document position by invoking the matching
//! `Hover` provider with `[handle, tagged URI, position]` and deserialising the
//! reply into `HoverResult::Struct`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: `Ok(None)`; deserialisation
//!   failures: `Common::Enum::SerializationError`.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::DTO::{HoverResult, Position, ProviderType},
};
use serde_json::json;
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<HoverResult::Struct>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::Hover,
	)
	.await?;

	match provider {
		Some(registration) => {
			let response = super::InvokeProvider::Fn(
				environment,
				&registration,
				vec![
					json!(registration.Handle),
					json!({ "external": document_uri.to_string(), "$mid": 1 }),
					json!(position_dto),
				],
			)
			.await?;

			if response.is_null() {
				Ok(None)
			} else {
				serde_json::from_value(response).map_err(|error| {
					Common::Enum::SerializationError {
						Description:format!(
							"Failed to deserialize HoverResult::Struct: {}",
							error
						),
					}
				})
			}
		},

		None => Ok(None),
	}
}

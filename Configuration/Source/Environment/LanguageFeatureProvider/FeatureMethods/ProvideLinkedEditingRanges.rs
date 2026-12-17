//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideLinkedEditingRanges
//!
//! ## What this is
//!
//! Provides linked editing ranges for a document position by invoking the
//! matching `LinkedEditingRange` provider in its owning sidecar with `[handle,
//! tagged URI, position]`.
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
		ProviderType::Enum::LinkedEditingRange,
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

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

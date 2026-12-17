//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods::ProvideCodeActions
//!
//! ## What this is
//!
//! Provides code actions for a document range by invoking the matching
//! `CodeAction` provider in its owning sidecar with `[handle, tagged URI, range
//! or selection, context]`.
//!
//! ## What it refuses
//!
//! - No matching provider or a null response: returns `Ok(None)`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use serde_json::{Value, json};
use url::Url;

pub(crate) async fn Fn(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_or_selection_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	let provider = super::super::ProviderLookup::get_matching_provider(
		environment,
		&document_uri,
		ProviderType::Enum::CodeAction,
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
					range_or_selection_dto,
					context_dto,
				],
			)
			.await?;

			if response.is_null() { Ok(None) } else { Ok(Some(response)) }
		},

		None => Ok(None),
	}
}

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideColorPresentations: provides color presentations for a color in a document
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <ColorInfo>) -> Result<Option<Value>,
//!   Error_Common::Enum>`: finds the matching `Color` provider and invokes the
//!   exact `ExtHostLanguageFeaturesShape` method `$provideColorPresentations`
//!   through `Forward::Request_Method` with `[handle, tagged URI, colorInfo]`;
//!   the color information's `range` is normalised through `Wire::ColorInfo` so
//!   a zero-based `{start, end}` range reaches the extHost as the flat
//!   one-based `IRange` shape.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the color or the presentation array; the sidecar JSON
//!   value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides color presentations for the given color through the matching
/// `Color` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	color_info_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	super::super::super::super::Forward::Request_Method::Fn(
		Environment,

		ProviderType::DTOProviderType::Color,

		&document_uri,

		"$provideColorPresentations",

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::ColorInfo::Fn(&color_info_dto),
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

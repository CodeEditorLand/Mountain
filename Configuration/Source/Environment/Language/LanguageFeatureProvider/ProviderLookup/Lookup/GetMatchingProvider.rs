//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::GetMatchingProvider: leaf

/// Returns the first registered provider of `feature_type` whose selector
/// accepts the document's language.
///
/// The language id is read from `OpenDocuments` when the document is open,
/// otherwise inferred from the URI extension, defaulting to `plaintext`.
/// Returns `Ok(None)` when no provider matches; the function has no error
/// path today.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:&Url,

	feature_type:ProviderType::Enum,
) -> Result<Option<ProviderRegistrationDTO>, Error_Common::Enum> {

	ReconcileLifecycle(Environment);

	let mut Providers = Vec::new();

	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.scan::<u64, ()>(.., |_, Provider| {
			Providers.push(Provider.clone());

			std::ops::ControlFlow::Continue(())
		});

	// Derive language: prefer DocumentState record, fall back to URI extension.
	let LanguageID:String = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(document_uri.as_str(), |_, Document| {
			Document.LanguageIdentifier.clone()
		})
		.unwrap_or_else(|| {
			// Document not yet opened via model:open - infer from file
			// extension.
			document_uri
				.path()
				.split('.')
				.next_back()
				.map(|Ext| {
					Compositional::Lookup! {
						Match: Ext,
						Rows: {
							"rs" => "rust",
							"ts" | "tsx" => "typescript",
							"js" | "jsx" | "mjs" | "cjs" => "javascript",
							"json" | "jsonc" => "json",
							"toml" => "toml",
							"yaml" | "yml" => "yaml",
							"md" => "markdown",
							"py" => "python",
							"go" => "go",
							"c" | "h" => "c",
							"cpp" | "cc" | "cxx" | "hpp" => "cpp",
						},
						Fallback: Ext,
					}
				})
				.unwrap_or("plaintext")
				.to_string()
		});

	for Provider in &Providers {
		if Provider.ProviderType != feature_type {
			continue;
		}

		// Selector shapes (all stored as JSON from Cocoon/Vine provider
		// registration): canonical array of filters, a single filter object
		// or a plain language string. `MatchesSelector` applies `language`,
		// `scheme` and `pattern` against the document URI.
		if Provider.MatchesSelector(document_uri.as_str(), &LanguageID) {
			if let Some(Kind) =
				Lifecycle::Types::Kind::Enum::FromProvider(feature_type)

			{
				Lifecycle::Registry::Lifecycle::EnsureProvider::Fn(
					Provider.Handle,

					Kind,
				);
			}

			return Ok(Some(Provider.clone()));
		}
	}

	#[cfg(feature = "Water_Generated")]
	if let Some(Resolution) = ResolveFeature(feature_type) {
		if Resolution.Provider == "Discard" {
			return Ok(None);
		}

		dev_log!(
			"extensions",

			"warn: [ProviderLookup] No registered {:?} provider for language \
			 '{}'; generated surface '{}' ({}, {})",
			feature_type,

			LanguageID,

			Resolution.Surface,

			Resolution.Provider,

			Resolution.State
		);

		return Ok(None);
	}

	dev_log!(
		"extensions",

		"warn: [ProviderLookup] No {:?} provider for language '{}' (uri={})",

		feature_type,

		LanguageID,

		document_uri
	);

	Ok(None)
}

use std::collections::BTreeSet;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
	dev_log,
};

use super::{
	super::{
		Native::Handle::Fn as Handle,
		Resolution::{
			Resolution::Struct as Resolution,
			ResolveFeature::Fn as ResolveFeature,
		},
	},
	ReconcileLifecycle::Fn as ReconcileLifecycle,
};

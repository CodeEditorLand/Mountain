//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::GetMatchingProviders: returns every registered provider of `feature_type` whose selector accepts the document, in ascending handle order

/// Returns every registered provider of `feature_type` whose selector
/// accepts the document, in ascending handle order.
///
/// Unlike `GetMatchingProvider`, which stops at the first match, this is for
/// features that upstream queries across all matching providers (completion
/// providers are registered per language feature, and an extension may
/// register several for the same document selector). The language id is read
/// from `OpenDocuments` when the document is open, otherwise resolved with the
/// shared `State::LanguageIDForPath::Fn` resolver, defaulting to `plaintext`
/// for unknown paths.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: &Url,

	feature_type: ProviderType::DTOProviderType,
) -> Result<Vec<ProviderRegistrationDTO>, Error_Common::ErrorCommon> {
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
	let LanguageID: String = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(document_uri.as_str(), |_, Document| {
			Document.LanguageIdentifier.clone()
		})
		.unwrap_or_else(|| {
			// Document not yet opened via model:open - resolve from the scanned
			// extension language associations and built-in VS Code tables.
			// `to_file_path` decodes percent escapes for `file:` URIs; other
			// schemes fall back to the URL path.
			let FilePath = document_uri.to_file_path().unwrap_or_else(|_| {
				std::path::PathBuf::from(document_uri.path())
			});

			LanguageIDForPath(
				&Environment.ApplicationState.Extension.ScannedExtensions,
				&FilePath,
			)
		});

	let mut Matching = Vec::new();

	for Provider in &Providers {
		if Provider.ProviderType != feature_type {
			continue;
		}

		if Provider.MatchesSelector(document_uri.as_str(), &LanguageID) {
			if let Some(Kind) =
				Lifecycle::Types::Kind::TypesKindEnum::FromProvider(
					feature_type,
				) {
				Lifecycle::Registry::Lifecycle::EnsureProvider::Fn(
					Provider.Handle,
					Kind,
				);
			}

			Matching.push(Provider.clone());
		}
	}

	Ok(Matching)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::{
		Language::LanguageFeatureProvider::State::LanguageIDForPath::Fn as LanguageIDForPath,
		LanguageFeatureProvider::Lifecycle,
	},
};
use super::ReconcileLifecycle::Fn as ReconcileLifecycle;

//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::GetMatchingProvider: returns the first registered provider of `feature_type` whose selector accepts the document's language

/// Returns the first registered provider of `feature_type` whose selector
/// accepts the document's language.
///
/// The language id is read from `OpenDocuments` when the document is open,
/// otherwise resolved with the shared `State::LanguageIDForPath::Fn` resolver
/// (scanned extension `contributes.languages` associations, then the built-in
/// VS Code tables), defaulting to `plaintext` for unknown paths. Returns
/// `Ok(None)` when no provider matches; the function has no error path today.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: &Url,

	feature_type: ProviderType::DTOProviderType,
) -> Result<Option<ProviderRegistrationDTO>, Error_Common::ErrorCommon> {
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
				Lifecycle::Types::Kind::TypesKindEnum::FromProvider(
					feature_type,
				) {
				Lifecycle::Registry::Lifecycle::EnsureProvider::Fn(
					Provider.Handle,
					Kind,
				);
			}

			return Ok(Some(Provider.clone()));
		}
	}

	#[cfg(feature = "Surface_Generated")]
	if let Some(Resolution) = ResolveFeature(feature_type) {
		if Resolution.Body.Provider == "Discard" {
			return Ok(None);
		}

		dev_log!(
			"extensions",
			"warn: [ProviderLookup] No registered {:?} provider for language \
			 '{}'; generated surface '{}' ({}, {})",
			feature_type,
			LanguageID,
			Resolution.Body.Member.as_str(),
			Resolution.Body.Provider.as_str(),
			Resolution.Body.RowState.as_str()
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
	dev_log,
};
use super::{
	super::{
		Native::Handle::Fn as Handle,
		Resolution::ResolveFeature::Fn as ResolveFeature,
	},
	ReconcileLifecycle::Fn as ReconcileLifecycle,
};

//! # Mountain::Environment::LanguageFeatureProvider::ProviderLookup: provider lookup and selector matching
//!
//! ## Contract
//!
//! - `GetMatchingProvider(<Environment>, <DocumentURI>, <FeatureType>) ->
//!   Result<Option<ProviderRegistrationDTO>, Error_Common::Enum>`: clones the
//!   registered providers, derives the language id from `OpenDocuments`
//!   (falling back to the URI extension, then `plaintext`), and returns the
//!   first provider of `<FeatureType>` whose selector accepts that language.
//! - `MUST` accept the selector shapes canonical array, `{ "language": ... }`
//!   object and plain string, treating `*` as a wildcard (mechanism: `match`
//!   over the parsed JSON).
//! - Refuses a missing provider without an error: logs a warning and returns
//!   `Ok(None)` (mechanism: `Ok(None)` return).
//!
//! ## Limits
//!
//! - No failure path exists in the body: the `Result` is always `Ok`.
//! - Selector matching reads only the `language` key; other selector fields are
//!   ignored.
//! - Registration order wins; the most specific selector is not preferred.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

/// Returns the first registered provider of `feature_type` whose selector
/// accepts the document's language.
///
/// The language id is read from `OpenDocuments` when the document is open,
/// otherwise inferred from the URI extension, defaulting to `plaintext`.
/// Returns `Ok(None)` when no provider matches; the function has no error
/// path today.
pub(super) async fn GetMatchingProvider(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:&Url,

	feature_type:ProviderType::Enum,
) -> Result<Option<ProviderRegistrationDTO>, Error_Common::Enum> {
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
					Connective::Lookup! {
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

		// Selector shapes (all stored as JSON from
		// CocoonService.RegisterProvider):   Canonical: [{ "language":
		// "typescript" }]   Wildcard:  [{ "language": "*" }]
		//   Legacy obj: { "language": ["typescript"] }
		//   Plain str: "*"
		let Matched = match M!(Provider.Selector |> Arrayed) {
			Some(SelectorArray) => {
				SelectorArray.iter().any(|S| {
					match M!(S |> Key("language")) {
						Some(L) if L.as_str() == Some(&LanguageID) => true,
						Some(L) if L.as_str() == Some("*") => true,
						Some(L) => {
							M!(L
								|> Arrayed
								|> Map(|Arr| {
									Arr.iter().any(|Item| {
										Item.as_str() == Some(&LanguageID)

											|| Item.as_str() == Some("*")
									})
								})
								|> Default)
						},
						None => false,
					}
				})
			},

			_ => {
				match M!(Provider.Selector |> Key("language")) {
					Some(LangValue) => {
						LangValue.as_str() == Some(&LanguageID)
							|| LangValue.as_str() == Some("*")
							|| M!(LangValue
								|> Arrayed
								|> Map(|Arr| {
									Arr.iter().any(|Item| {
										Item.as_str() == Some(&LanguageID)

											|| Item.as_str() == Some("*")
									})
								})
								|> Default)
					},

					_ => {
						match M!(Provider.Selector |> Str) {
							Some(LangStr) => {
								LangStr == &LanguageID || LangStr == "*"
							},

							_ => false,
						}
					},
				}
			},
		};

		if Matched {
			return Ok(Some(Provider.clone()));
		}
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

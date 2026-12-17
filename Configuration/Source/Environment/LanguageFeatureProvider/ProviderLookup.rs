//! # Mountain::Environment::LanguageFeatureProvider::ProviderLookup
//!
//! ## What this is
//!
//! Provider lookup and matching: `get_matching_provider` scans
//! `LanguageProviders` for the feature type, derives the language id from
//! `OpenDocuments` or the URI extension, and matches selector shapes
//! (canonical array, `{language: [...]}`, `*`, plain string).
//!
//! ## What it refuses
//!
//! - No matching provider: logged as a warning and `Ok(None)`.

use CommonLibrary::{Error::Common, LanguageFeature::DTO::ProviderType};
use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

pub(super) async fn get_matching_provider(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:&Url,

	feature_type:ProviderType::Enum,
) -> Result<Option<ProviderRegistrationDTO>, Common::Enum> {
	let mut Providers = Vec::new();

	let _ = environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.scan::<u32, ()>(.., |_, Provider| {
			Providers.push(Provider.clone());

			std::ops::ControlFlow::Continue(())
		});

	// Derive language: prefer DocumentState record, fall back to URI extension.
	let LanguageID:String = environment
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
					Backplane::Lookup! {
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

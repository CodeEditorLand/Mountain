//! Provider lookup and matching utilities.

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
					match Ext {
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
						Other => Other,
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
		let Matched = match Provider.Selector.as_array() {
			Some(SelectorArray) => {
				SelectorArray.iter().any(|S| {
					match S.get("language") {
						Some(L) if L.as_str() == Some(&LanguageID) => true,
						Some(L) if L.as_str() == Some("*") => true,
						Some(L) => {
							L.as_array()
								.map(|Arr| {
									Arr.iter().any(|Item| {
										Item.as_str() == Some(&LanguageID)
											|| Item.as_str() == Some("*")
									})
								})
								.unwrap_or(false)
						},
						None => false,
					}
				})
			},

			_ => {
				match Provider.Selector.get("language") {
					Some(LangValue) => {
						LangValue.as_str() == Some(&LanguageID)
							|| LangValue.as_str() == Some("*")
							|| LangValue
								.as_array()
								.map(|Arr| {
									Arr.iter().any(|Item| {
										Item.as_str() == Some(&LanguageID)
											|| Item.as_str() == Some("*")
									})
								})
								.unwrap_or(false)
					},

					_ => {
						match Provider.Selector.as_str() {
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

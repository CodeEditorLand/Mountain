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
//! - Under `Water_Generated`, `ResolveFeature` maps a `ProviderType` to its
//!   generated VS Code surface via `Generated::ILanguageFeaturesService` and
//!   resolves the row through `Generated::Index::Contract::Registry::Find` (or
//!   `Override::Surfaces::SURFACES` first under `Water_Override`). `Native` and
//!   `Handle` dispatch through `Generated::Index::Contract::Registry::{Native,
//!   Handle}`.
//!
//! ## Limits
//!
//! - No failure path exists in the body: the `Result` is always `Ok`.
//! - Selector matching reads only the `language` key; other selector fields are
//!   ignored.
//! - Registration order wins; the most specific selector is not preferred.
//! - The legacy registration scan remains the default/passthrough path:
//!   generated rows supply surface metadata and native/override resolution, not
//!   a synthetic `ProviderRegistrationDTO`.

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	dev_log,
};

/// A resolved generated (or authored override) surface row.
#[cfg(feature = "Water_Generated")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {

	/// Matched VS Code surface.
	pub Surface:&'static str,

	/// Tile id.
	pub Tile:&'static str,

	/// Match kind.
	pub Match:&'static str,

	/// Dispatch provider (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider:&'static str,

	/// Row state (`ProductTile` or `Override`).
	pub State:&'static str,
}

/// Resolves the VS Code surface for a `ProviderType` from the generated
/// `ILanguageFeaturesService` map.
#[cfg(feature = "Water_Generated")]
pub fn ResolveSurface(feature_type:ProviderType::Enum) -> Option<&'static str> {

	crate::Generated::ILanguageFeaturesService(feature_type)
}

/// Resolves a surface row, preferring the authored `Override` table when
/// `Water_Override` is enabled and falling back to the generated table.
#[cfg(feature = "Water_Generated")]
pub fn ResolveRow(Surface:&str) -> Option<Resolution> {

	#[cfg(feature = "Water_Override")]
	if let Some(Row) = crate::Override::Surfaces::SURFACES
		.iter()
		.find(|Row| Row.Surface == Surface)

	{
		return Some(Resolution {
			Surface:Row.Surface,
			Tile:Row.Tile,
			Match:Row.Match,
			Provider:Row.Provider,
			State:Row.State,
		});
	}

	crate::Generated::Index::Contract::Registry::Find(Surface).map(|Row| {
		Resolution {
			Surface:Row.Surface,
			Tile:Row.Tile,
			Match:Row.Match,
			Provider:Row.Provider,
			State:Row.State,
		}
	})
}

/// Resolves the generated row for a `ProviderType` through the feature map.
#[cfg(feature = "Water_Generated")]
pub fn ResolveFeature(feature_type:ProviderType::Enum) -> Option<Resolution> {

	ResolveRow(ResolveSurface(feature_type)?)
}

/// Replays a generated `Native` handler keyed by `(Surface, Args)`.
#[cfg(feature = "Water_Generated")]
pub fn Native(Surface:&str, Args:&str) -> Result<String, String> {

	crate::Generated::Index::Contract::Registry::Native(Surface, Args)
}

/// Dispatches a surface through the manual tile registry, the authored
/// override table (under `Water_Override`), the generated registry (`Native`
/// replay), and finally the generic `Relay` tile for a generated `Passthrough`
/// row.
#[cfg(feature = "Water_Generated")]
pub fn Handle(Surface:&str, Args:&str) -> Result<String, String> {

	if let Some(Result) = crate::Tile::Handle(Surface, Args) {
		return Result;
	}

	#[cfg(feature = "Water_Override")]
	if crate::Override::Surfaces::SURFACES
		.iter()
		.any(|Row| Row.Surface == Surface)

	{
		let Some(Row) = ResolveRow(Surface) else {
			return Err(format!("Unknown_Surface:{}", Surface));
		};

		return match Row.Provider {
			"Native" => Native(Surface, Args),

			"Relay" => Err(format!("Relay:{}", Surface)),

			"Discard" => Ok(String::new()),

			_ => {
				match crate::Relay::Handle(Surface, Args) {
					Some(Result) => Result,

					None => Err(format!("Passthrough:{}", Surface)),
				}
			},
		};
	}

	let Outcome =
		crate::Generated::Index::Contract::Registry::Handle(Surface, Args);

	match Outcome {
		Err(Error) if Error.starts_with("Passthrough:") => {
			match crate::Relay::Handle(Surface, Args) {
				Some(Result) => Result,

				None => Err(Error),
			}
		},

		Other => Other,
	}
}

/// Resolves a `ProviderType` and replays its `Native` handler when the
/// resolved row is `Native`.
#[cfg(feature = "Water_Generated")]
pub fn ResolveNative(
	feature_type:ProviderType::Enum,

	Args:&str,
) -> Option<Result<String, String>> {

	let Resolution = ResolveFeature(feature_type)?;

	(Resolution.Provider == "Native").then(|| {
		crate::Generated::Index::Contract::Registry::Native(
			Resolution.Surface,

			Args,
		)
	})
}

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

		// Selector shapes (all stored as JSON from
		// CocoonService.RegisterProvider):   Canonical: [{ "language":
		// "typescript" }]   Wildcard:  [{ "language": "*" }]
		//   Legacy obj: { "language": ["typescript"] }
		//   Plain str: "*"

		if match M!(Provider.Selector |> Arrayed) {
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
		} {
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

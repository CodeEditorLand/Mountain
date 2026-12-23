//! # LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup: provider lookup and selector matching
//!
//! ## Contract
//!
//! - `GetMatchingProvider(<Environment>, <DocumentURI>, <FeatureType>) ->
//!   Result<Option<ProviderRegistrationDTO>, Error_Common::Enum>`: clones the
//!   registered providers, derives the language id from `OpenDocuments`
//!   (falling back to the URI extension, then `plaintext`), and returns the
//!   first provider of `<FeatureType>` whose selector accepts the document.
//! - `MUST` accept the selector shapes canonical array, `{ "language": ... }`
//!   object and plain string, treating `*` as a wildcard, and honour the
//!   selector's `scheme` and `pattern` filters against the document URI
//!   (mechanism: `ProviderRegistrationDTO::MatchesSelector`).
//! - Refuses a missing provider without an error: logs a warning and returns
//!   `Ok(None)` (mechanism: `Ok(None)` return).
//! - `ReconcileLifecycle(<Environment>)`: prunes `Lifecycle` entries whose
//!   handle is absent from the live `LanguageProviders` map and is called by
//!   `GetMatchingProvider`, `Resolve::Fn`/`Release`, `Hierarchy::Request` and
//!   Sky's language-feature IPC route, so RPC-boundary registrations that
//!   bypass `Registration::RegisterProvider` (and their unregistrations) never
//!   leave stale lifecycle state. `GetMatchingProvider` also calls
//!   `Lifecycle::EnsureProvider` for the matched handle so such a registration
//!   gets a lifecycle entry on first use.
//! - Under `Water_Generated`, `ResolveFeature` maps a `ProviderType` to its
//!   generated VS Code surface via `Generated::ILanguageFeaturesService` and
//!   resolves the row through `TileSet::Find::<TileSet::Generated>` (or
//!   `TileSet::Find::<TileSet::Override>` first under `Water_Override`).
//!   `Native` dispatches through
//!   `Generated::Index::Contract::Registry::Native`; `Handle` composes
//!   `Tile::Handle` with `TileSet::First` (Override before Generated), then
//!   `Generated::Index::Contract::Registry::Handle` and the `Relay` fallback.
//! - `ProvideRawValue(<Environment>, <ProviderType>, <DocumentURI>,
//!   <Parameters>) -> Result<Option<Value>, Error_Common::Enum>`: resolves the
//!   matching provider and returns its raw sidecar reply without DTO
//!   deserialisation, for callers whose reply carries extension-host wire
//!   shapes (`$mid` URI components, compressed suggestion arrays). Raw
//!   completion items use `FeatureMethods::Resolve::CompletionItemsRaw` instead
//!   so the reply's `x` cache id is recorded and `_providerHandle` is annotated
//!   for `$resolveCompletionItem`/`$releaseCompletionItems`.
//! - Under `Water_Override`, a row whose `Provider` is `"Relay"` dispatches
//!   through `crate::Relay::Handle(Surface, Args)` and falls back to
//!   `Err("Relay:<Surface>")` when no relay route handles the surface.
//!
//! ## Limits
//!
//! - No failure path exists in the body: the `Result` is always `Ok`.
//! - Selector matching ignores the `notebookType` filter; a malformed `pattern`
//!   glob rejects that entry.
//! - Registration order wins; the most specific selector is not preferred.
//! - The legacy registration scan remains the default/passthrough path:
//!   generated rows supply surface metadata and native/override resolution, not
//!   a synthetic `ProviderRegistrationDTO`.

use std::collections::BTreeSet;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::Lifecycle,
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
	if let Some(Row) = crate::TileSet::Find::<crate::TileSet::Override>(Surface)
	{
		return Some(Resolution {
			Surface:Row.Surface,
			Tile:Row.Tile,
			Match:Row.Match,
			Provider:Row.Provider,
			State:Row.State,
		});
	}

	crate::TileSet::Find::<crate::TileSet::Generated>(Surface).map(|Row| {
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
/// override table (under `Water_Override`, selected by `TileSet::First`), the
/// generated registry (`Native` replay), and finally the generic `Relay` tile
/// for a generated `Passthrough` row.
#[cfg(feature = "Water_Generated")]
pub fn Handle(Surface:&str, Args:&str) -> Result<String, String> {
	if let Some(Result) = crate::Tile::Handle(Surface, Args) {
		return Result;
	}

	#[cfg(feature = "Water_Override")]
	if matches!(
		crate::TileSet::First(Surface),
		Some(crate::TileSet::Layer::Override)
	) {
		let Some(Row) = ResolveRow(Surface) else {
			return Err(format!("Unknown_Surface:{}", Surface));
		};

		return match Row.Provider {
			"Native" => Native(Surface, Args),

			"Relay" => {
				match crate::Relay::Handle(Surface, Args) {
					Some(Result) => Result,

					None => Err(format!("Relay:{}", Surface)),
				}
			},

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
pub(crate) async fn GetMatchingProvider(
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
			if let Some(Kind) = Lifecycle::Kind::FromProvider(feature_type) {
				Lifecycle::EnsureProvider(Provider.Handle, Kind);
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

/// Prunes lifecycle entries whose handle is no longer in the live provider
/// registration map.
///
/// RPC-boundary registrations (gRPC `RegisterProvider`, generic-notification
/// dispatch and the MainThread registration effects) insert directly into
/// `LanguageProviders`; their matching unregistrations remove from that map
/// without calling `Lifecycle::ProviderUnregistered`, so this reconciliation
/// is the self-heal for the lifecycle provider/session/inline-list entries.
pub(crate) fn ReconcileLifecycle(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {
	let mut Live:BTreeSet<u32> = BTreeSet::new();

	let _ = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.LanguageProviders
		.scan::<u64, ()>(.., |_, Provider| {
			Live.insert(Provider.Handle);

			std::ops::ControlFlow::Continue(())
		});

	Lifecycle::Reconcile(|Handle| Live.contains(&Handle));
}

/// Forwards one provider request and returns the raw sidecar reply.
///
/// The Wind IPC language-feature bridge uses this for provider kinds whose
/// extension-host reply is not shaped like the typed `Common::LanguageFeature`
/// DTOs: URI fields arrive as `$mid` URI components and completion results
/// arrive as the compressed suggest DTO. The raw reply is returned unchanged
/// so the renderer can revive URIs and inflate suggestions.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as
/// `Error_Common::Enum`.
pub(crate) async fn ProvideRawValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Provider:ProviderType::Enum,

	DocumentURI:&Url,

	Parameters:Vec<serde_json::Value>,
) -> Result<Option<serde_json::Value>, Error_Common::Enum> {
	super::FeatureMethods::Forward::Request(
		Environment,
		Provider,
		DocumentURI,
		Parameters,
	)
	.await
}

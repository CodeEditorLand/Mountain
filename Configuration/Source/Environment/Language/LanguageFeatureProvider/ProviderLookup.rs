//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup: provider lookup and selector matching
//!
//! ## Contract
//!
//! - `GetMatchingProvider(<Environment>, <DocumentURI>, <FeatureType>) ->
//!   Result<Option<ProviderRegistrationDTO>, Error_Common::Enum>`: clones the
//!   registered providers, derives the language id from `OpenDocuments`
//!   (falling back to the URI extension, then `plaintext`), and returns the
//!   first provider of `<FeatureType>` whose selector accepts the document.
//! - `GetMatchingProviders(<Environment>, <DocumentURI>, <FeatureType>) ->
//!   Result<Vec<ProviderRegistrationDTO>, Error_Common::Enum>`: the same
//!   selector match, but returns every matching provider in ascending handle
//!   order. Completion uses it because upstream queries all completion
//!   providers and a narrow provider registered ahead of the language's main
//!   provider must not mask the real items.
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
//!   `Lifecycle::Registry::Lifecycle::EnsureProvider::Fn` for the matched
//!   handle so such a registration gets a lifecycle entry on first use.
//! - Under `Surface_Generated`, `ResolveFeature` maps a `ProviderType` to its
//!   generated VS Code surface via `Generated::ILanguageFeaturesService` and
//!   resolves the row through
//!   `TileSet::Query::Find::Fn::<TileSet::Generated::TileSetGenerated>` (or
//!   `TileSet::Query::Find::Fn::<TileSet::Override::TileSetOverride>` first
//!   under `Surface_Override`). `Native` dispatches through
//!   `Surface::Projection::Contract::Registry::Native`; `Handle` composes
//!   `Tile::Layer::Handle::Fn` with `TileSet::First::Fn` (Override before
//!   Generated), then `Surface::Projection::Contract::Registry::Handle` and the
//!   `Relay::Handle::Fn` fallback.
//! - `ProvideRawValue(<Environment>, <ProviderType>, <DocumentURI>,
//!   <Parameters>) -> Result<Option<Value>, Error_Common::Enum>`: resolves the
//!   matching provider and returns its raw sidecar reply without DTO
//!   deserialisation, for callers whose reply carries extension-host wire
//!   shapes (`$mid` URI components, compressed suggestion arrays). Raw
//!   completion items use `FeatureMethods::Resolve::CompletionItemsRaw` instead
//!   so the reply's `x` cache id is recorded and `_providerHandle` is annotated
//!   for `$resolveCompletionItem`/`$releaseCompletionItems`.
//! - Under `Surface_Override`, a row whose `Provider` is `"Relay"` dispatches
//!   through `crate::Relay::Handle::Fn(Surface, Args)` and falls back to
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

pub mod Lookup;

pub mod Native;

pub mod Resolution;

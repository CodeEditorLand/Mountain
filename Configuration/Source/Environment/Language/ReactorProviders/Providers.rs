//! # LibraryMountain::Environment::Language::ReactorProviders::Providers: provider descriptor catalog
//!
//! ## Contract
//!
//! - `Catalog::Build()` derives every provider kind descriptor from the Track
//!   registration table (`Registration::Const` for the snake-case notification
//!   wires) and the generated Rest ownership rows (`MainThreadOwnership::Rows`
//!   for the camelCase `$register*` wires), plus relay-only kinds
//!   (`FileDecoration`) whose invocation is a manifest `Reverse/<wire>/Request`
//!   handler that the generated `RPC::METHODS` table does not list, then
//!   enriches each kind from the generated generated facts
//!   (`ILanguageFeaturesService`, `Provide_Method`, `RPC::METHODS`) and the
//!   canonical `ReactorSchema` plane where those features are compiled.
//! - `Catalog::Build()` derives registration API descriptors from the
//!   `vscode-api.json` rows and `vscode-dts.json` surface pairs whose member is
//!   `register*Provider`. A row maps to a provider kind when its normalized
//!   name equals, prefixes or is prefixed by a normalized registration wire
//!   token (lowercase alphanumerics, strip leading `register` and trailing
//!   `provider`/`support` case-insensitively); no explicit API-to-kind mapping
//!   table exists. Rows unmatched to a kind map to a derived non-`ProviderType`
//!   protocol descriptor (`Providers::Protocols`); rows matched by neither are
//!   recorded as `Gap::APIWithoutProviderKind`.
//! - `Catalog::Build()` derives protocol descriptors from the generated Rest
//!   `Proxies` table, the generated transport manifest reverse routes and the
//!   generated `RPC::METHODS` rows. They are separate from `ProviderType` kinds
//!   and never enter the provider kind plan. A descriptor is retained when it
//!   exposes a provider-style callback, is referenced by a mapped registration
//!   API row, or carries a manifest-declared request wire listed in
//!   `Providers::Protocols::Provider_Reverse_Request_Wires` (the provider
//!   reverse-request senders, including the AI settings-search fan-out).
//! - A generated `ILanguageFeaturesService` tile surface
//!   (`VSCodeAPI/<namespace>/<member>`) is normalized to the canonical dotted
//!   API key (`<namespace>.<member>`) before checking the schema plane. Kinds
//!   the map omits fall back to an exact normalized-token match against the
//!   generated tables `VSCodeAPI/languages/register*Provider` surface rows.
//! - `Summary::Build(&Catalog)` reports counts, sorted structural gaps, the
//!   `Reactor::Capability` coverage (each kind requires a capability with a
//!   `Fallback::Legacy` policy) and the `Reactor::Routing` compatible/parity
//!   reports of the descriptor plan.
//! - The provider kind and ExtHost protocol `Provider` rows are the canonical
//!   `SurfaceDescriptor` rows emitted by `Maintain Codegen Transport`
//!   (`DeriveTransport::Transport::Project::SurfaceDescriptor`, families
//!   `LanguageFeaturesProvider` and `LanguageFeaturesProtocol`) from upstream
//!   VS Code facts; this module keeps no local descriptor builder.
//! - `Catalog::Current()` builds once per process behind `OnceLock`.
//!
//! ## Limits
//!
//! - Registration API rows require the `ReactorSchema` feature (embedded Rest
//!   facts); invocation and feature surfaces require `Surface_Generated`.
//!   Missing features contribute zero rows rather than panicking.
//! - Kinds are enumerated from the Track registration table plus the
//!   hand-declared `Relay_Providers` wires that the generated transport
//!   manifest declares as reverse requests and the generated RPC table does not
//!   list, so a provider kind absent from both the Track table and the relay
//!   table is not listed even if a generated table knows it.
//! - Descriptors are declared metadata, not behavioural proof.

pub mod APIDescriptor;

pub mod Catalog;

pub mod Descriptor;

pub mod Gap;

pub mod ProtocolDescriptor;

pub mod Protocols;

pub mod RegistrationWire;

pub mod Summary;

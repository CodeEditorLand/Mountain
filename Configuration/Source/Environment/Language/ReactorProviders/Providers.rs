//! # LibraryMountain::Environment::Language::ReactorProviders::Providers: provider descriptor catalog
//!
//! ## Contract
//!
//! - `Catalog::Build()` derives every provider kind descriptor from the two
//!   existing Track registration tables (`MainRegistration::Const` for the
//!   camelCase `$register*` wires and `Registration::Const` for the snake-case
//!   notification wires), then enriches each kind from the generated Water
//!   facts (`ILanguageFeaturesService`, `Provide_Method`, `RPC::METHODS`) and
//!   the canonical `ReactorSchema` plane where those features are compiled.
//! - `Catalog::Build()` derives registration API descriptors from the
//!   `vscode-api.json` rows and `vscode-dts.json` surface pairs whose member is
//!   `register*Provider`. A row maps to a provider kind when its normalized
//!   name equals, prefixes or is prefixed by a normalized registration wire
//!   token (strip `register`, trailing `Provider`/`Support`, lowercase
//!   alphanumerics); no explicit API-to-kind mapping table exists. Unmatched
//!   rows are recorded as `Gap::ApiWithoutProviderKind`.
//! - A generated `ILanguageFeaturesService` tile surface
//!   (`VSCodeAPI/<namespace>/<member>`) is normalized to the canonical dotted
//!   API key (`<namespace>.<member>`) before checking the schema plane.
//! - `Summary::Build(&Catalog)` reports counts, sorted structural gaps, the
//!   `Reactor::Capability` coverage (each kind requires a capability with a
//!   `Fallback::Legacy` policy) and the `Reactor::Routing` compatible/parity
//!   reports of the descriptor plan.
//! - `Catalog::Current()` builds once per process behind `OnceLock`.
//!
//! ## Limits
//!
//! - Registration API rows require the `ReactorSchema` feature (embedded Rest
//!   facts); invocation and feature surfaces require `Water_Generated`. Missing
//!   features contribute zero rows rather than panicking.
//! - Kinds are enumerated from the registration tables, so a provider kind that
//!   appears in neither Track table is not listed even if a generated table
//!   knows it.
//! - Descriptors are declared metadata, not behavioural proof.

pub mod ApiDescriptor;

pub mod Catalog;

pub mod Descriptor;

pub mod Gap;

pub mod RegistrationWire;

pub mod Summary;

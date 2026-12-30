//! # LibraryMountain::Test::ProviderLookup: ProviderLookup resolution and generated surface test
//!
//! ## Contract
//!
//! - `OverrideAndNativeResolution`: asserts
//!   `ProviderLookup::Resolution::ResolveSurface`/`ResolveFeature` map a
//!   `ProviderType` through the generated feature map, prefer the authored
//!   `Override::Surfaces` row under `Surface_Override` (the registration row is
//!   `Discard`, so it acknowledges without relaying), replay a `Native` row
//!   through `Surface::Projection::Contract::Registry::Native`/`Handle` and the
//!   `ProviderLookup` wrappers, and return `None` for an unmapped variant.
//! - `Relay_Override_Dispatches_Through_Relay`: asserts a `Relay` override
//!   dispatches through the generic Cocoon relay.
//! - `SchemaSymbolsResolveThroughGeneratedTableAndOverrides`: asserts every
//!   generated row resolves through `ProviderLookup::Resolution::ResolveRow` to
//!   its generated identity, every `ProviderType` variant either resolves
//!   through the generated feature map to a generated language surface (32
//!   mapped) or returns `None` (23 unmapped, including
//!   `setNotebookTypeResolver`), every `Native` handler replays through
//!   `Registry` and `ProviderLookup::Native` with manual tiles winning, and
//!   every authored override row reuses the generated tile/match over a
//!   generated `Passthrough` row and wins under `Surface_Override` (195
//!   authored overrides: 108 `Discard`, 46 `Native`, 41 `Relay`).
//!
//! ## Limits
//!
//! - Reads only the committed generated surface table, override table and
//!   generated feature map; read-only, no receipt or file is written.
//! - Requires `Surface_Generated`; the default feature set enables it.
//! - Override precedence itself is asserted only under `Surface_Override`; the
//!   default feature set enables it.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "ProviderLookup/Resolution.rs"]
pub mod Resolution;

#[path = "ProviderLookup/Support.rs"]
mod Support;

mod OverrideSurfaces {
	pub fn Rows() -> &'static [LibraryMountain::Surface::Projection::Surfaces::Row] {
		LibraryMountain::Surface::Projection::Surfaces::Override_Rows()
	}
}

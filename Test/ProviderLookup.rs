//! # LibraryMountain::Test::ProviderLookup: ProviderLookup resolution and generated surface test
//!
//! ## Contract
//!
//! - `OverrideAndNativeResolution`: asserts
//!   `ProviderLookup::Resolution::ResolveSurface`/`ResolveFeature` map a
//!   `ProviderType` through the generated feature map, prefer the authored
//!   `SurfaceDescriptor` `Override` row under `Surface_Override` (the
//!   registration row is `Discard`, so it acknowledges without relaying),
//!   proves a `Native` effective classification is a manual Mountain tile
//!   with no fabricated `SurfaceNative` replay row (`Handle` dispatches the
//!   manual tile), and return `None` for an unmapped variant.
//! - `Relay_Override_Dispatches_Through_Relay`: asserts a `Relay` override
//!   dispatches through the generic Cocoon relay.
//! - `SchemaSymbolsResolveThroughGeneratedTableAndOverrides`: asserts every
//!   canonical `SurfaceDescriptor` `Surface` family row resolves through
//!   `ProviderLookup::Resolution::ResolveRow` to its canonical identity, every
//!   `ProviderType` variant either resolves through the generated feature map
//!   to a generated language surface (32 mapped) or returns `None` (23
//!   unmapped, including `setNotebookTypeResolver`), a `Native` classification
//!   is a manual tile that `ProviderLookup::Native::Handle` dispatches (no
//!   `SurfaceNative` replay rows exist), and every `Override` row reuses the
//!   generated tile/match over a generated `Passthrough` row and wins under
//!   `Surface_Override` (221 classified `VSCodeAPI` members: 47 `Native`, 3
//!   `Relay`, 170 `Discard` with typed `StockExtHost:*` reasons, 1 explicit
//!   `Passthrough` `VSCodeAPI/env/openExternal`).
//!
//! ## Limits
//!
//! - Reads only the canonical `SurfaceDescriptor` projection (generated and
//!   override rows) and the generated feature map; read-only, no receipt or
//!   file is written.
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
	pub fn Rows() -> &'static [&'static Common::Notice::SurfaceDescriptor] {
		LibraryMountain::Surface::Projection::Surfaces::Override_Rows()
	}
}

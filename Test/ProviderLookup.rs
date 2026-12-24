//! # LibraryMountain::Test::ProviderLookup: generated ProviderLookup parity test
//!
//! ## Contract
//!
//! - `GeneratedTableMatchesMapAndDictionary`: asserts the emitted
//!   `Generated::Index::Surfaces::SURFACES`, `Generated::Matrix::TILE` and
//!   `Generated::Index::Surfaces::NATIVE` match
//!   `../Water/Target/Map/Mountain.json` and the unique surface set of
//!   `../Water/Target/Dictionary.json` (402 generated product rows: 28 Native /
//!   374 Passthrough; map and dictionary carry 403 rows).
//! - `ParityReceiptCounts`: asserts `../Water/Target/Parity.json` and
//!   `../Water/Target/receipts/Parity.json` report declared 404, observed +
//!   unexercised == declared, and mismatch 0.
//! - `OverrideAndNativeResolution`: asserts `ProviderLookup::ResolveFeature`
//!   maps a `ProviderType` through the generated feature map, prefers the
//!   authored `Override::Surfaces` row under `Water_Override` (the registration
//!   row is `Discard`, so it acknowledges without relaying), and that
//!   `Generated::Index::Contract::Registry::Native`/`Handle` replay a Native
//!   row.
//! - `SchemaSymbolsResolveThroughGeneratedTableAndOverrides`: asserts every
//!   schema language-feature symbol, the 402 generated rows, the 403
//!   map/dictionary rows, the 32 `ProviderType` mappings, the 28 Native
//!   handlers and the 195 authored overrides (108 `Discard` for pure
//!   notification/registration surfaces, 46 `Native` for manual-tile
//!   instruction surfaces, 41 `Relay` for manual-tile relay and Cocoon-relayed
//!   surfaces) resolve to the same surface identity; records the single
//!   unmapped schema interface symbol (`setNotebookTypeResolver`) as explicit
//!   absence (no invented mapping).
//! - `MountainParityReceiptIsWrittenAndDeterministic`: writes
//!   `../Water/Target/receipts/Mountain.json` with parity counts and input
//!   digests, and asserts the bytes are deterministic.
//!
//! ## Limits
//!
//! - Reads the committed Water `Target/` receipts; does not regenerate them.
//! - Writes only `../Water/Target/receipts/Mountain.json`; all other inputs are
//!   read-only.
//! - Requires `Water_Generated`; compiled out of the default feature set.
//! - Override rows are read from the checked-in override tree directly so the
//!   table is verified under `Water_Generated`; override precedence itself is
//!   asserted only under `Water_Override`.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "ProviderLookup/Generated.rs"]
pub mod Generated;

#[path = "ProviderLookup/Receipt.rs"]
pub mod Receipt;

#[path = "ProviderLookup/Resolution.rs"]
pub mod Resolution;

#[path = "ProviderLookup/Support.rs"]
mod Support;

#[path = "../Configuration/Override/Water/Surfaces.rs"]
mod OverrideSurfaces;

#[path = "../Configuration/Override/Water/Matrix.rs"]
mod OverrideMatrix;


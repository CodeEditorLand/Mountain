//! # LibraryMountain::Test::TileSet: generic surface layer tests
//!
//! ## Contract
//!
//! - `Manual_Layer_Mirrors_Tile_Table`: asserts
//!   `TileSet::Manual::TileSetManual` rows mirror
//!   `Tile::Registry::Tiles::Const` (same length and values), every manual
//!   surface is found and an unknown surface is `None`.
//! - `Generated_And_RPC_Layers_Mirror_Their_Tables`: asserts the `Generated`
//!   and `RPC` layers mirror `Surface::Projection::Surfaces::Rows()` and
//!   `Generated::RPC::HANDLERS`, and `Query::Find::Fn` returns the matching
//!   row.
//! - `Override_Layer_Mirrors_Its_Table` (`Surface_Override`): asserts the
//!   `Override` layer mirrors `Surface::Projection::Surfaces::Override_Rows()`.
//! - `First_Reports_Layer_Precedence`: asserts `TileSet::First::Fn` reports
//!   manual -> RPC family -> Override -> Generated for a representative surface
//!   of each layer and `None` for an unknown surface.
//!
//! ## Limits
//!
//! - Static/type-level only: no dispatch, no runtime environment.
//! - Requires `Surface_Generated`; compiled out of the default feature set.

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

#[path = "TileSet/Layer.rs"]
pub mod Layer;

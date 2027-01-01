//! # LibraryMountain::TileSet: the surface layers as generic row sets
//!
//! ## Contract
//!
//! - `Trait::MountainTileSet`: a layer of surface rows with `type Row`, `rows() ->
//!   &'static [Self::Row]`, `surface(Row) -> &'static str` and a default
//!   `find(Surface) -> Option<&'static Self::Row>` linear scan.
//! - `Manual::TileSetManual`, `RPC::TileSetRPC`, `Override::TileSetOverride` and
//!   `Generated::TileSetGenerated`: marker types implementing `Trait::MountainTileSet` for the
//!   manual `Tile::Registry::Tiles::Const` layer, the generated
//!   `Generated::RPC::HANDLERS` rows, the authored
//!   `Surface::Projection::Surfaces::Override_Rows()` rows and the generated
//!   `Surface::Projection::Surfaces::Rows()` rows.
//! - `Query::Contains::Fn::<Set>(Surface)`, `Query::Find::Fn::<Set>(Surface)`
//!   and `Query::Each::Fn::<Set>(Visit)`: generic membership, lookup and
//!   iteration over any `TileSet`.
//! - `Layer::TileSetLayerEnum` / `First::Fn(Surface)` (`Surface_Generated`): the first
//!   layer that serves `Surface` in precedence order manual -> RPC family ->
//!   Override -> Generated; `None` when no layer serves it.
//! - `MUST` keep every layer's rows in its owning table
//!   (`Tile::Registry::Tiles::Const`, `Generated::RPC::HANDLERS`,
//!   `Surface::Projection::Surfaces::Override_Rows()`,
//!   `Surface::Projection::Surfaces::Rows()`), never a copied list.
//! - Refuses an unknown surface by returning `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `find` is a linear scan; the generated tables are sorted, the manual table
//!   is sorted, but no binary search is attempted.
//! - `First` classifies ownership only: it does not dispatch. The RPC family
//!   also serves `ExtHostRPC/<Shape>/$<method>` method surfaces that have no
//!   handler row, so the prefix rule stays alongside the RPC rows.
//! - `RPC`, `Override` and `Generated` exist only under `Surface_Generated` /
//!   `Surface_Override`; `Manual` exists in both feature sets (its rows are
//!   empty without `Surface_Generated` because `Tile::Registry::Tiles::Const`
//!   is generated-gated).
//! - No caching: each call rescans the layer.
//!
//! ## Hierarchy
//!
//! - `Trait`: the layer trait.
//! - `Manual`, `RPC`, `Override`, `Generated`: marker types and their trait
//!   impls.
//! - `Query`: `Contains`, `Find`, `Each`.
//! - `Layer`: the layer enum.
//! - `First`: the first-serving-layer lookup.

pub mod First;

pub mod Generated;

pub mod Layer;

pub mod Manual;

pub mod Override;

pub mod Query;

pub mod RPC;

pub mod Trait;

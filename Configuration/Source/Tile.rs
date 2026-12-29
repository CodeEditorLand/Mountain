//! # LibraryMountain::Tile: the manual tile registry
//!
//! ## Contract
//!
//! - `Registry::Tiles::Const`: every manual tile surface id in sorted order.
//! - `Registry::Known::Fn(Surface) -> bool`: whether a manual tile serves
//!   `Surface`.
//! - `Evidence::Evidence_Of::Fn(Surface) -> &'static [&'static str]`: the
//!   tile's borrowed `file:line` evidence rows, empty when no manual tile
//!   serves `Surface`.
//! - `Evidence::Family_Evidence::Fn() -> [&'static [&'static str]; 2]`: the
//!   family tiles' borrowed evidence rows (`RPC::Family`, `Relay`).
//! - `Evidence::Evidence_Errors::Fn(MountainRoot) -> Vec<String>`: checks every
//!   manual tile and family `EVIDENCE` row names an existing `.rs` file, a line
//!   inside that file and a non-empty symbol description; empty when every row
//!   resolves.
//! - `Path_Errors::Fn(MountainRoot) -> Vec<String>`: checks every manual tile's
//!   `Path::Files::SourceFile::Fn(Surface)` exists and
//!   `Path::Extract::FromSource::Fn` round-trips the surface id; empty when the
//!   manual tree matches `Configuration/Source/<Surface>.rs`.
//! - `Layer::Handle::Fn(Surface, Args) -> Option<Result<String, String>>`:
//!   composes the manual `Tile::Registry::Tiles::Const` layer and the
//!   `RPC::Family` layer through `TileSet::First`: returns `Some(tile
//!   decision)` when `Surface` is in the manual layer,
//!   `Some(RPC::Family::Handle(Surface, Args))` for any `ExtHostRPC/...`
//!   surface under `Surface_Generated`, and `None` otherwise, so dispatch
//!   precedence is manual -> RPC family -> Override -> Generated -> Relay
//!   (Passthrough fallback, applied by `ProviderLookup::Native::Handle::Fn`).
//! - `Layer::Dispatch::Fn(Surface, Args) -> Result<String, String>`: the
//!   runtime call boundary used by the IPC/RPC handlers. Under
//!   `Surface_Generated` it is `ProviderLookup::Native::Handle::Fn(Surface,
//!   Args)` (full registry precedence); without the generated tree it falls
//!   back to `Layer::Handle::Fn` (manual tiles) and `Relay::Relay::Fn`.
//! - `MUST` compare against each tile's `SURFACE` const, never a duplicated
//!   string literal.
//! - Refuses nothing: `None` means "no manual tile" (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `Tiles`, `Known`, `Evidence_Of`, `Family_Evidence`, `Evidence_Errors`,
//!   `Path_Errors` and the `RPC::Family` branch require `Surface_Generated` (the
//!   generated tree); `Handle` and `Dispatch` compile in both feature sets
//!   (`Handle` composes through `TileSet::First` under `Surface_Generated` and
//!   calls the manual layer directly without it).
//! - The `VSCodeAPI` tile modules are declared in `Library.rs` under
//!   `VSCodeAPI` with files under `Configuration/Source/VSCodeAPI/`, so their
//!   layout matches `Path::Files::SourceFile::Fn(Surface)`; `Tiles`, `Known`,
//!   `Evidence_Of` and `Handle` cover every declared tile.
//! - Pure decision only: the caller performs the transport side effects.
//! - `Evidence_Errors` checks the file and line range, not the semantic truth
//!   of the description text.
//!
//! ## Hierarchy
//!
//! - `Registry`: `Tiles`, `Known`.
//! - `Evidence`: `Evidence_Of`, `Family_Evidence`, `Evidence_Errors`,
//!   `Check_Rows`.
//! - `Path_Errors`: the manual path check.
//! - `Layer`: `Handle`, `Manual_Handle`, `Dispatch`.

pub mod Evidence;

pub mod Layer;

pub mod Path_Errors;

pub mod Registry;

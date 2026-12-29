//! # LibraryMountain::Tile::Layer: manual tile layer dispatch
//!
//! ## Contract
//!
//! - `Handle::Fn(Surface, Args) -> Option<Result<String, String>>`: composes
//!   the manual `Tile::Registry::Tiles::Const` layer and the `RPC::Family`
//!   layer through `TileSet::First`.
//! - `Dispatch::Fn(Surface, Args) -> Result<String, String>`: the runtime call
//!   boundary used by the IPC/RPC handlers.
//! - `Manual_Handle::Fn`: the manual `Source` tile layer (surface id -> pure
//!   decision function).
//! - Refuses nothing: `None` means "no manual tile" (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `Handle` and `Dispatch` compile in both feature sets; `Handle` composes
//!   through `TileSet::First` under `Surface_Generated` and calls the manual
//!   layer directly without it.
//! - Pure decision only: the caller performs the transport side effects.
//! - Nothing at this level: declaration file; the children own each layer.

pub mod Dispatch;

pub mod Handle;

pub mod Manual_Handle;

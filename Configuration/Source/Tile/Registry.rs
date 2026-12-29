//! # LibraryMountain::Tile::Registry: manual tile ids and membership
//!
//! ## Contract
//!
//! - `Tiles::Const`: every manual tile surface id in sorted order.
//! - `Known::Fn(Surface) -> bool`: whether a manual tile serves `Surface`.
//! - `MUST` compare against each tile's `SURFACE` const, never a duplicated
//!   string literal.
//!
//! ## Limits
//!
//! - `Tiles::Const` and `Known::Fn` require `Surface_Generated` (the generated
//!   tree).
//! - Nothing at this level: declaration file; the children own the table and
//!   the membership check.

pub mod Known;

pub mod Tiles;

//! # LibraryMountain::Path::Roots::Tree: tree roots and tile-id prefix
//!
//! ## Contract
//!
//! - `Root`, `SourceRoot`, `GeneratedRoot`, `SourceGeneratedRoot`,
//!   `OverrideRoot` and `TilePrefix`: the tree roots and the `Mountain/`
//!   tile-id prefix, aliases of the Common constants.
//! - `MUST` keep one spelling of the tree roots and the `Mountain/` tile
//!   prefix.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod GeneratedRoot;

pub mod OverrideRoot;

pub mod Root;

pub mod SourceGeneratedRoot;

pub mod SourceRoot;

pub mod TilePrefix;

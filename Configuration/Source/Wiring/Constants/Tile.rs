//! # LibraryMountain::Wiring::Constants::Tile: tile identity constants
//!
//! ## Contract
//!
//! - `Tile::Const`, `Surface::Const`, `Shape::Const` and `Method::Const`: the
//!   `$executeCommand` tile id, matched surface, shape and method segments.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod Method;

pub mod Shape;

pub mod Surface;

pub mod Tile;

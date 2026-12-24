//! # LibraryMountain::Override: authored override tree
//!
//! ## Contract
//!
//! - Includes `Configuration/Override/Water/Module.rs`, the generated-style
//!   module index, and `Matrix`, the override tile table `(tile, candidate,
//!   match)`.
//! - Each `<Surface>.rs` replaces the Water-generated file for that surface
//!   without touching `Configuration/Generated/Water/` or
//!   `Configuration/Source/`.
//! - `MUST NOT` edit the generated-style index by hand.
//!
//! ## Limits
//!
//! - Gated behind `Water_Override` (which implies `Water_Generated`); with the
//!   feature off the tree is not compiled and lookup falls from manual Source
//!   straight to Generated.

include!("../../Override/Water/Module.rs");

/// Override tile table (`Configuration/Override/Water/Matrix.rs`).
pub mod Matrix {
	include!("../../Override/Water/Matrix.rs");
}

//! # LibraryMountain::Override: authored override tree
//!
//! ## Contract
//!
//! - Includes `Configuration/Override/Surface/Surfaces.rs`, the authored
//!   override surface row table emitted by Maintain Codegen Surface from the
//!   typed surface policy.
//! - `MUST NOT` edit the emitted table by hand.
//!
//! ## Limits
//!
//! - Gated behind `Surface_Override` (which implies `Surface_Generated`); with
//!   the feature off the tree is not compiled and lookup falls from manual
//!   Source straight to Generated.

include!("../../Override/Surface/Surfaces.rs");

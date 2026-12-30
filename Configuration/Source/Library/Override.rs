//! # LibraryMountain::Override: authored override tree
//!
//! ## Contract
//!
//! - `Surfaces`: `Configuration/Override/Surface/Surfaces.rs`, the authored
//!   override surface row table emitted by Maintain Codegen Surface from the
//!   typed surface policy.
//! - `MUST NOT` edit the emitted table by hand.
//!
//! ## Limits
//!
//! - Gated behind `Surface_Override` (which implies `Surface_Generated`); with
//!   the feature off the tree is not compiled and lookup falls from manual
//!   Source straight to Generated.

// Declared as a module file because the generator emits inner doc comments at
// its top; `include!` rejects those after the module opening brace.
#[path = "../../Override/Surface/Surfaces.rs"]
pub mod Surfaces;

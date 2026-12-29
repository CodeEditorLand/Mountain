//! # LibraryMountain::Tile::Evidence: manual tile evidence rows
//!
//! ## Contract
//!
//! - `Evidence_Of::Fn(Surface) -> &'static [&'static str]`: the tile's borrowed
//!   `file:line` evidence rows, empty when no manual tile serves `Surface`.
//! - `Family_Evidence::Fn() -> [&'static [&'static str]; 2]`: the family tiles'
//!   borrowed evidence rows (`RPC::Family`, `Relay`).
//! - `Evidence_Errors::Fn(MountainRoot) -> Vec<String>`: checks every manual
//!   tile and family `EVIDENCE` row names an existing `.rs` file, a line inside
//!   that file and a non-empty symbol description; empty when every row
//!   resolves.
//!
//! ## Limits
//!
//! - `Evidence_Errors` checks the file and line range, not the semantic truth
//!   of the description text.
//! - Requires `Surface_Generated` (the generated tree).
//! - Nothing at this level: declaration file; the children own each check.

pub mod Check_Rows;

pub mod Evidence_Errors;

pub mod Evidence_Of;

pub mod Family_Evidence;

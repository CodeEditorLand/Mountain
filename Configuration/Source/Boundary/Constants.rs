//! # LibraryMountain::Boundary::Constants: product-plane forbidden tables
//!
//! ## Contract
//!
//! - `Forbidden_Tokens::Const`: research/driver artifacts that must never be
//!   read by the product plane (`Keys.json`, `Keys.rs`, `Research/`,
//!   `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
//!   `Shortcuts.json`).
//! - `Forbidden_Deps::Const`: research/driver crates the product build must
//!   never depend on.
//! - `MUST` alias `Common::Boundary`'s tables; no local copy.
//!
//! ## Limits
//!
//! - Requires `Surface_Generated` (generated row table and route gate).
//! - Nothing at this level: declaration file; the children own each constant.

pub mod Forbidden_Deps;

pub mod Forbidden_Tokens;

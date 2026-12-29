//! # LibraryMountain::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Scan_Text_Ignores_Comments_And_Names_Code_Hits`: proves `//` comments are
//!   not facts and code hits are line-numbered.
//! - `Deps_Of_Reports_Only_Forbidden_Product_Dependencies`: proves the manifest
//!   scan reports forbidden crates in the three dependency sections and ignores
//!   product crates.
//! - `Current_Tree_Reports_Boundary_State`: proves the live Mountain tree has
//!   no forbidden references, research files, forbidden dependencies or local
//!   classification ledgers, `Silent == 0`, 403 generated rows (0 candidate
//!   rows; every Maintain Codegen Surface row is a `ProductTile` with a
//!   declared provider and tile: 28 `Native` and 375 `Passthrough`),
//!   `Passed()` is true and `Check()` returns the exact detail.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (403 generated rows, 0
//!   candidate rows, 28 Native / 375 Passthrough) against the compiled
//!   Maintain Codegen Surface table; no Water route partition or switch ledger
//!   is read.
//! - Requires `Surface_Generated`; compiled out of the default feature set.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Boundary/State.rs"]
pub mod State;

#[path = "Boundary/HelperTests.rs"]
mod HelperTests;

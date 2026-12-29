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
//!   rows today; all rows `ProductTile`), the unclassified set equals the
//!   passthrough rows the Water route partition does not classify, and
//!   `Passed()` is true iff no candidate row and no unclassified row remain.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (403 generated rows, 0
//!   candidate rows) and keeps `Passed()` tied to the route partition and
//!   `RouteState.json` corroboration evidence.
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

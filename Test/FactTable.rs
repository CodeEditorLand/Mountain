//! # LibraryMountain::Test::FactTable: generic Rest-fact table tests
//!
//! ## Contract
//!
//! - `FactTable_Rows_Borrow_Their_Generated_Stores`: asserts the
//!   `AgentDirectories`, `EffectClaims`, `Freezes`, `Commands`, `Environment`
//!   and `Terminals` implementations expose the rows of their generated stores.
//! - `Const_Only_Tables_Adapt_Generated_Values`: asserts the const-only
//!   `Constants`, `TauriConfig` and `Lifecycle` adapters cover every generated
//!   constant and borrow its value.
//! - `Walk_And_Find_Are_Generic`: asserts `Rows`, `Walk`, `Find`, `Contains`
//!   and `Count` work through the `FactTable` bound.
//!
//! ## Limits
//!
//! - Static/type-level only: no runtime environment or build script.
//! - The const-only adapters list names; the drift test compares their row
//!   counts with the generated files' `pub const` lines but does not inspect
//!   the generated files' symbol names.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "FactTable/FactTable.rs"]
pub mod FactTable;
#[path = "FactTable/Support.rs"]
mod Support;

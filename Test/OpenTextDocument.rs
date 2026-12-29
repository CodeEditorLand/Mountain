//! # LibraryMountain::Test::OpenTextDocument: `workspace.openTextDocument` tile tests
//!
//! ## Contract
//!
//! - `Relay_Emits_Show_Text_Document_For_Array_And_Object_Args`: proves the
//!   tile returns the `sky://window/showTextDocument` instruction for `[uri]`,
//!   `{"uri": uri}` and `{"0": uri}` arguments.
//! - `Relay_Acks_Null_For_Empty_Or_Missing_URI`: proves an empty string, an
//!   empty array and a non-string first argument return the JSON `null` ack.
//! - `Relay_Refuses_Invalid_Args`: proves non-JSON arguments return
//!   `Invalid_Args:`.
//! - `Tile_Implements_Surface_Contract_And_Names_Its_Evidence`: proves `Tile`
//!   implements the generated `Surface` trait with the exact `TILE`/`SURFACE`
//!   identity and that `EVIDENCE` names the borrowed Mountain file and line.
//!
//! ## Limits
//!
//! - Pure decision tests: no Tauri `AppHandle` is constructed and no event is
//!   emitted.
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

#[path = "OpenTextDocument/Tile.rs"]
pub mod Tile;

#[path = "OpenTextDocument/Support.rs"]
mod Support;

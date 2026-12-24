//! # LibraryMountain::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Mountain, "Mountain")` expands the
//!   single test `Assembly_Graph_Validates`.
//! - `MUST` assert that `LibraryMountain::Assembly::Graph()` folds and
//!   validates (`Graph.Nodes` non-empty and `Validate()` is `Ok`),
//!   `Materials()` and `Addresses()` are non-empty, `Declaration().Check()`
//!   passes, and the closure from `Node::Assembly("Mountain")` contains every
//!   material, every `Provides` key and every material provider (mechanism:
//!   macro-generated `expect` and `assert!` calls).
//! - Refuses a graph that fails to fold or validate when `Graph()` returns
//!   `Err(String)` or `Validate()` returns `Err` (mechanism: `expect` panic
//!   fails the test).
//! - Refuses a declaration that fails `Check` or an empty material or address
//!   list when `Check()` returns `Err(String)` or an assertion fails
//!   (mechanism: `expect` and `assert!`).
//! - Refuses a closure that omits a declared material, provided key or provider
//!   (mechanism: `assert!` over `Graph.Closure`).
//!
//! ## Limits
//!
//! - Does not assert that every material has an address: it asserts only that
//!   `Addresses()` is non-empty.
//! - Does not execute the assembly or its materials: it folds, validates and
//!   checks the declaration only.
//! - Does not test material implementations beyond their names appearing in the
//!   graph closure.
//!
//! Because: every Element's assembly shares the same shape, so the shared
//! macro keeps the assertion set identical across Elements.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Compositional::Element_Assembly_Test!(Mountain, "Mountain");

use LibraryMountain as Mountain;

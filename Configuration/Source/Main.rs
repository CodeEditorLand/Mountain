//! # LibraryMountain::Main: the binary target's own root
//!
//! ## Contract
//!
//! - `main()`: calls `LibraryMountain::main()` and nothing else.
//! - `MUST NOT` define a second start-up path: the binary delegates to the
//!   library entry point.
//!
//! ## Limits
//!
//! - Does not own behaviour beyond forwarding to the library; startup logic
//!   belongs to `Library::main` / `Binary::Main::Entry::Boot::Fn`.
//!
//! Because: `Source/Library.rs` is also a `pub fn main` for embedders, and
//! Cargo rejects one source file shared by the library and binary targets
//! ("present in multiple build targets").
//!
//! Crate root: this file is the binary root and owns only `main`.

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

fn main() { LibraryMountain::main(); }

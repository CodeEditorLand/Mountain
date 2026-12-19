//! # Main: the binary target's own root
//!
//! ## What this is
//!
//! The entry point of the `Mountain` binary. It exists so the binary and the
//! library do not share one file.
//!
//! ## Why it exists
//!
//! `Source/Library.rs` is the library root, and it also defines `pub fn main`
//! so an embedder can start the application without a `main` of its own. Cargo
//! reported that file as "present in multiple build targets" while `[[bin]]`
//! pointed at it, which is a real ambiguity rather than a style preference:
//! the same source compiled twice, once as a library and once as a binary.
//!
//! This file is the binary's root and does nothing but call the library. The
//! library keeps its `pub fn main`, the binary gets a root of its own, and the
//! two targets stop sharing a path.
//!
//! ## What it refuses
//!
//! - A second start-up path: everything here is one call, so there is no
//!   behaviour that could drift from the library's.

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

fn main() { Mountain::main(); }

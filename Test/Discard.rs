//! # LibraryMountain::Test::Discard: the silent-null gate over Mountain source
//!
//! ## Contract
//!
//! - `Source_Has_No_Silent_Null`: walks every `*.rs` under
//!   `Configuration/Source` and asserts
//!   `Store::Foundation::Discard::Scan_Source::Fn` reports `Silent == 0` for
//!   each file; fails naming the files and counts when any raw
//!   `Ok(Value::Null)` / `Ok(json!(null))` remains.
//! - `Typed_Acks_Are_Present`: asserts the tree carries at least one
//!   `Discard::Ack::Fn` / `Discard::Ack_With::Fn` call (`Typed > 0`), so the
//!   gate cannot pass by deletion alone.
//!
//! ## Limits
//!
//! - Counts AST-visible syntactic forms only; `Discard::Ack::Fn` /
//!   `Ack_With::Fn` reason text is not proven semantically true.
//! - Expression-macro bodies (`effect!`, `Compositional::Trigger!`,
//!   `assert_eq!`) are not descended into by `syn`; intentional nulls inside
//!   them are migrated to `Discard::Ack` by convention and test expectations
//!   inside assertions plus match patterns are not returns.
//! - Does not scan `Configuration/Generated/Surface` (Maintain-owned),
//!   `Configuration/Build.rs` or `Test/`.
//!
//! Because: the Mountain conversion mission requires
//! `Scan_Source(...).Silent == 0` over Mountain source.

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

#[path = "Discard/Discard.rs"]
pub mod Discard;

#[path = "Discard/Support.rs"]
mod Support;

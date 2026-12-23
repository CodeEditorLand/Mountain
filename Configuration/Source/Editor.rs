//! # LibraryMountain::Editor: the native editor primitives realised from the projection
//!
//! ## Contract
//!
//! - Declares `Model`, the projection of the `Editor` plan: one struct per
//!   selected type and one function per realised member.
//! - `MUST NOT` hold a handwritten operation: a member that is not in the
//!   projection is not in this module, so the two cannot drift.
//! - Refuses a member the projection did not support by naming it in
//!   `<Type>::UNSUPPORTED` (mechanism: generated `const` in
//!   `Generated/Rest/EditorModel.rs`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Model` owns the realised types
//!   and operations.
//! - No plan is read at run time; the plan is consumed at build time only, so
//!   the binary carries no plan file and no parser.
//!
//! Schema index: this file declares `Model` and holds no definition of its own.

pub mod Model {
	//! # LibraryMountain::Editor::Model: the projection, expanded
	//!
	//! ## Contract
	//!
	//! - Generated Rust: one struct per selected type, one function per
	//!   realised member, and an associated `UNSUPPORTED` list naming the
	//!   members the projection refused.
	//! - `MUST NOT` hold a handwritten definition: `build.rs` writes
	//!   `Generated/Rest/EditorModel.rs` and this module only `include!`s it.
	//!
	//! ## Limits
	//!
	//! - Nothing at this level: `include!` of `Generated/Rest/EditorModel.rs`;
	//!   the generator owns every item.
	//! - No plan is read at run time; the invocation is a literal emitted at
	//!   build time, so nothing is opened when the binary runs.

	// The lowering parenthesises every operand it composes, because precedence
	// is decided by the plan rather than by the shape of the emitted tokens.
	// That is deliberate and it is correct; the redundant parens rustc would
	// otherwise report are the cost of it, and they belong to generated code,
	// not to a reviewer's diff.
	#![allow(unused_parens)]

	include!("../Generated/Rest/EditorModel.rs");
}

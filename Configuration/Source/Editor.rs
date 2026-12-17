//! # Editor: the native editor primitives realised from the projection
//!
//! ## What this is
//!
//! The consumer context. `Model` is the generated type and its operations,
//! generated from the `Editor` plan in `Knowledge.redb` by `build.rs` through
//! `Macro::Plan`.
//!
//! ## Why it exists
//!
//! The upstream behaviour this module reproduces is described in a plan
//! file, not in handwritten Rust. Nothing here knows TypeScript, OXC or the
//! shape of Microsoft's repository: it knows a wire format, and it fails to
//! build when the wire format moves. That is what makes a change upstream
//! able to change native behaviour without a change here.
//!
//! ## What it refuses
//!
//! - A handwritten operation: an operation that is not in the projection is not
//!   in this module, so the two cannot drift.
//! - A silent gap: the members the projection refused are named in
//!   `Position::UNSUPPORTED`, so a reader can see what is missing.
//! - A runtime plan read: the plan is consumed at build time only, so the
//!   binary carries no plan file and no parser.
//!
//! Schema index: `Editor` declares the realised editor primitives.

pub mod Model {

	//! # Editor::Model: the projection, expanded
	//!
	//! ## What this is
	//!
	//! Generated Rust: one struct per selected type, one function per realised
	//! member, and an associated `UNSUPPORTED` list naming the members the
	//! projection refused. `build.rs` writes the macro invocation into
	//! `OUT_DIR`; this file includes it and declares nothing of its own.
	//!
	//! ## Why it exists
	//!
	//! The whole point of the vertical slice is that this file is empty of
	//! decisions. If a behaviour here is wrong, the projection is wrong or the
	//! lowering is wrong - never this file, because there is nothing in it to
	//! be wrong.
	//!
	//! ## What it refuses
	//!
	//! - A handwritten definition: anything added here would be a second source
	//!   of truth for the same type.
	//! - A runtime plan read: the invocation is a literal emitted at build
	//!   time, so nothing is opened when the binary runs.

	// The lowering parenthesises every operand it composes, because precedence
	// is decided by the plan rather than by the shape of the emitted tokens.
	// That is deliberate and it is correct; the redundant parens rustc would
	// otherwise report are the cost of it, and they belong to generated code,
	// not to a reviewer's diff.
	#![allow(unused_parens)]

	include!(concat!(env!("OUT_DIR"), "/EditorModel.rs"));
}

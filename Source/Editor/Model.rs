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
//! - A handwritten definition: anything added here would be a second source of
//!   truth for the same type.
//! - A runtime plan read: the invocation is a literal emitted at build time, so
//!   nothing is opened when the binary runs.

// The lowering parenthesises every operand it composes, because precedence is
// decided by the plan rather than by the shape of the emitted tokens. That is
// deliberate and it is correct; the redundant parens rustc would otherwise
// report are the cost of it, and they belong to generated code, not to a
// reviewer's diff.
#![allow(unused_parens)]

include!(concat!(env!("OUT_DIR"), "/EditorModel.rs"));

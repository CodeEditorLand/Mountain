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

pub mod Model;

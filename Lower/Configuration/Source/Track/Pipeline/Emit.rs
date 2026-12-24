//! # Track::Pipeline::Emit: derive, then lower
//!
//! ## Contract
//!
//! - `Struct`: one emission - the generated source and the files it was derived
//!   from.
//! - `Fn::Fn(Root) -> Result<Struct, String>`: derives the model with
//!   `Derive::Fn`, lowers it with `Generate::Fn::Fn`, and returns the text with the
//!   input list.
//! - Refuses a derivation or generation error, including an empty dispatch
//!   sequence, by returning the messages as `Err` (mechanism: `Result<Struct,
//!   String>`); nothing is written.
//!
//! ## Limits
//!
//! - Does not write the output or emit `rerun-if-changed` directives; the build
//!   script owns both.
//! - A derivation error is flattened to one joined string; the individual
//!   messages are not preserved as a list.

pub mod Struct;

pub mod Fn;

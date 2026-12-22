//! # Track::Emit: derive, then lower
//!
//! ## Contract
//!
//! - `Struct`: one emission - the generated source and the files it was derived
//!   from.
//! - `Fn(Root) -> Result<Struct, String>`: derives the model with `Derive::Fn`,
//!   lowers it with `Generate::Fn`, and returns the text with the input list.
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

use std::path::Path;

/// One emission: the generated source and the files it was derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The generated Rust.
	pub Text:String,

	/// Every file the derivation read, relative to Mountain's root.
	pub Input:Vec<String>,
}

/// Derive and lower one Mountain root.
pub fn Fn(Root:&Path) -> Result<Struct, String> {

	let Record = super::Derive::Fn(Root).map_err(|Each| Each.join("\n"))?;

	let Text = super::Generate::Fn(&Record)?;

	Ok(Struct { Input:Record.Input, Text })
}

//! # Track::Emit: derive, then lower
//!
//! ## What this is
//!
//! The one call a build script makes: read the tree, produce the generated
//! source.
//!
//! ## Why it exists
//!
//! A build script should hold only the parts that are about building - where
//! the root is and where the output goes. The decision about what the model
//! contains belongs in a library function a test can call, because a build
//! script cannot be unit-tested and a wrong model is the most likely reason a
//! consumer fails.
//!
//! ## What it refuses
//!
//! - A partial emission: a derivation error is returned as text, never written.
//! - A silent empty model: an empty dispatch sequence is a derivation error.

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

	Ok(Struct { Text, Input:Record.Input })
}

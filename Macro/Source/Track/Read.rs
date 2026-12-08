//! # Track::Read: one Rust file, parsed
//!
//! ## What this is
//!
//! Reads a path and parses it with `syn`, returning the file or a message that
//! names the path.
//!
//! ## Why it exists
//!
//! Every step of the derivation begins with a file. A missing or unparsable
//! file has to be a message naming the path, not a panic in a build script and
//! not a silently empty list.
//!
//! ## What it refuses
//!
//! - A silent miss: the error names the path and the reason.
//! - A text-only read: a file that does not parse is an error, because the
//!   derivation reads syntax.

use std::path::Path;

/// Read and parse one Rust file.
pub fn Fn(Path:&Path) -> Result<syn::File, Vec<String>> {
	let Text = match std::fs::read_to_string(Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	match syn::parse_file(&Text) {
		Ok(Each) => Ok(Each),

		Err(Each) => Err(vec![format!("{}: {Each}", Path.display())]),
	}
}

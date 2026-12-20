//! # Track::Read: one Rust file, parsed
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<syn::File, Vec<String>>`: reads `Path` as UTF-8 text
//!   and parses it with `syn::parse_file`.
//! - `MUST` name the path in every error message (mechanism: `format!` with
//!   `Path.display()`).
//! - Refuses an unreadable file and an unparsable file by returning `Err` with
//!   the path and reason (mechanism: `Result` + `match` on `syn::parse_file`).
//!
//! ## Limits
//!
//! - Does not aggregate errors: a failure returns one message in a
//!   `Vec<String>`.
//! - Does not check the file's extension or resolve modules and imports; it
//!   only reads and parses one file.
//!
//! Because: a missing or unparsable file must be a message naming the path,
//! not a panic or a silently empty list.

use std::path::Path;

/// Read and parse one Rust file.
///
/// # Errors
///
/// Returns `Err` with one message naming `Path` when the file cannot be read or
/// does not parse as Rust.
pub fn Fn(Path:&Path) -> Result<syn::File, Vec<String>> {

	let Text = M!(Take_Ok(std::fs::read_to_string(Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	match syn::parse_file(&Text) {
		Ok(Each) => Ok(Each),

		Err(Each) => Err(vec![format!("{}: {Each}", Path.display())]),
	}
}

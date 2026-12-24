//! # Protocol::Wire::Codec::Fn: the keys the handler reads.

use std::path::Path;
use super::Source::Const as SOURCE;
use super::Domain::Const as DOMAIN;
use super::Found::Struct::Struct as Found;

/// The keys the handler reads.
///
/// Scans every `.rs` file under `Domain::Const` recursively in sorted path
/// order, and falls back to `Source::Const` when that directory is absent.
///
/// # Errors
///
/// Returns the error from `Track::Syntax::Read` when a file cannot be read or
/// parsed, or a message when the handler reads no parameter key.
pub fn Fn(Root:&Path) -> Result<Vec<String>, Vec<String>> {
	let Base = Root.join(DOMAIN);

	let (Target, Files) = match Base.is_dir() {
		true => (DOMAIN, Hosted::Walk::Files::Fn(&Base, Some("rs"))),

		false => (SOURCE, vec![Root.join(SOURCE)]),
	};

	let mut Keys:Vec<String> = Vec::new();

	for Each in Files {
		let Parsed = crate::Track::Syntax::Read::Fn(&Each)?;

		syn::visit::Visit::visit_file(&mut Found { Keys:&mut Keys }, &Parsed);
	}

	match Keys.is_empty() {
		true => Err(vec![format!("`{Target}` reads no parameter key")]),

		false => Ok(Keys),
	}
}

//! # Protocol::Wire::Encoding::Fn: the keys the encoder emits.

/// The keys the encoder emits, in source order.
///
/// # Errors
///
/// Returns the error from `Track::Syntax::Read` when the file cannot be read or
/// parsed, or a message when no key is found.
pub fn Fn(Root: &Path) -> Result<Vec<String>, Vec<String>> {
	let Parsed = crate::Track::Syntax::Read::Fn(&Root.join(SOURCE))?;

	let mut Keys: Vec<String> = Vec::new();

	syn::visit::Visit::visit_file(&mut Found { Keys: &mut Keys }, &Parsed);

	match Keys.is_empty() {
		true => Err(vec![format!("`{SOURCE}` states no key")]),

		false => Ok(Keys),
	}
}

use std::path::Path;

use super::{
	Found::Struct::EncodingFoundRow as Found,
	Source::Const as SOURCE,
};

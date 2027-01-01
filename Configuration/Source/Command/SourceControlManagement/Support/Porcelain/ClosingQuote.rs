//! # LibraryMountain::Command::SourceControlManagement::Support::Porcelain::ClosingQuote: quoted path scan
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<usize>`: index of the closing `"` of a C-style quoted
//!   path, honouring backslash escapes; `None` when no closing quote exists.
//!
//! ## Limits
//!
//! - Assumes the input starts with the opening quote; skips the first
//!   character.

/// Index of the closing `"` of a C-style quoted path, honouring backslash
/// escapes.
pub(in crate::Command::SourceControlManagement) fn Fn(
	Quoted: &str,
) -> Option<usize> {
	let mut Escaped = false;

	for (Index, Char) in Quoted.char_indices().skip(1) {
		if Escaped {
			Escaped = false;
		} else if Char == '\\' {
			Escaped = true;
		} else if Char == '"' {
			return Some(Index);
		}
	}

	None
}

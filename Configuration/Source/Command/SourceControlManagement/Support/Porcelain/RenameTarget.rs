//! # LibraryMountain::Command::SourceControlManagement::Support::Porcelain::RenameTarget: rename path extraction
//!
//! ## Contract
//!
//! - `Fn(&str) -> &str`: returns the new path of one porcelain path field, or
//!   the field itself when it is not a rename/copy pair.
//! - `MUST` recognise the ` -> ` arrow only outside a C-style quoted field,
//!   because a quoted path may itself contain ` -> ` (mechanism:
//!   `ClosingQuote::Fn`).
//!
//! ## Limits
//!
//! - Returns the trimmed input when no rename arrow is found.

/// Returns the new path of one porcelain path field, or the field itself when
/// it is not a rename/copy pair. A quoted path may itself contain ` -> `, so
/// the arrow is only recognised outside a C-style quoted field.
pub(in crate::Command::SourceControlManagement) fn Fn(RawPath:&str) -> &str {
	let Trimmed = RawPath.trim();

	if Trimmed.starts_with('"') {
		if let Some(End) = super::ClosingQuote::Fn(Trimmed) {
			let Rest = Trimmed[End + 1..].trim_start();

			if let Some(After) = Rest.strip_prefix("->") {
				return After.trim();
			}
		}

		return Trimmed;
	}

	match Trimmed.split_once(" -> ") {
		Some((_, New)) => New.trim(),

		None => Trimmed,
	}
}

//! # LibraryMountain::ProcessManagement::ExtractDevTag: Cocoon dev-log tag parser
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> Option<String>`: returns the lowercased tag when `Line`
//!   starts with `[DEV:<TAG>]` and `<TAG>` is non-empty and consists only of
//!   `A-Z`, `-`, `_`.
//! - Refuses bare stdout, an empty tag, or a tag with any other character by
//!   returning `None` (mechanism: `Option`/`?` and the character check).
//! - Without the `DevLog` Cargo feature the parser compiles to a constant
//!   `None`: the `[DEV:` literal does not survive into a product build, so
//!   every Cocoon line falls back to the catch-all `cocoon` tag.
//!
//! ## Limits
//!
//! - Does not validate that the tag names a known sink; the caller falls back
//!   to the catch-all `cocoon` tag on `None`.
//! - Ignores any text after the closing `]`.

/// Extracts and lowercases the `[DEV:<TAG>]` tag from a Cocoon stdout line.
#[cfg(feature = "DevLog")]
pub fn Fn(Line:&str) -> Option<String> {

	let Stripped = Line.strip_prefix("[DEV:")?;

	let (TagUpper, _Rest) = Stripped.split_once(']')?;

	if TagUpper.is_empty() {
		return None;
	}

	// Reject anything that isn't a simple tag ident - prevents stray
	// `[DEV: something with space]` headers from being treated as tags.
	if !TagUpper.chars().all(|C| C.is_ascii_uppercase() || C == '-' || C == '_')

	{
		return None;
	}

	Some(TagUpper.to_ascii_lowercase())
}

/// Without the `DevLog` feature no `[DEV:<TAG>]` line is recognised; the
/// caller's catch-all `cocoon` tag applies to every line.
#[cfg(not(feature = "DevLog"))]
pub fn Fn(_Line:&str) -> Option<String> { None }

/// Proves `Fn` strips known uppercase tags, rejects plain text, and rejects
/// malformed or empty tags.
#[cfg(all(test, feature = "DevLog"))]
mod Tests {
	use super::Fn;

	/// Asserts a `[DEV:BOOTSTRAP-STAGE]` prefix yields
	/// `Some("bootstrap-stage")`.
	#[test]
	fn StripsKnownTag() {
		assert_eq!(
			Fn("[DEV:BOOTSTRAP-STAGE] [Bootstrap] stage=Environment \
			    event=start"),
			Some("bootstrap-stage".to_string())
		);
	}

	/// Asserts a line without the `[DEV:` prefix yields `None`.
	#[test]
	fn RejectsPlainText() {
		assert_eq!(Fn("plain stdout line"), None);
	}

	/// Asserts malformed, empty, or unterminated tags yield `None`.
	#[test]
	fn RejectsMalformed() {
		assert_eq!(Fn("[DEV: BOOT] x"), None);

		assert_eq!(Fn("[DEV:]"), None);

		assert_eq!(Fn("[DEV:BOOT"), None);
	}
}

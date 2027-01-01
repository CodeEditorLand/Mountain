//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SingleSegmentMatch: single-segment glob
//!
//! ## Contract
//!
//! - `Fn(Pattern: &str, Segment: &str) -> bool`: `*` matches any sequence of
//!   characters (including none), `?` matches exactly one character, and `\`
//!   escapes the following `*`, `?` or `\` so it is matched literally. Patterns
//!   without `*`, `?` or `\` compare literally.
//! - Delegates the anchored whole-segment match to
//!   `Hosted::Glob::Match_Escaped::Fn`; refuses a pattern that cannot consume
//!   the whole segment with `false`.
//!
//! ## Limits
//!
//! - Does not support character classes (`[abc]`) or brace alternation
//!   (`{a,b}`).
//! - Never matches across `/`: callers split the path into segments first.

/// Matches one path segment against a glob pattern.
pub(crate) fn Fn(Pattern: &str, Segment: &str) -> bool {
	Hosted::Glob::Match_Escaped::Fn(Pattern, Segment)
}

/// Proves literal, `*`, `?`, escape and Unicode single-character matching.
#[cfg(test)]
mod Tests {
	use super::Fn;

	/// Asserts literal comparison and `*` fragment matching stay anchored.
	#[test]
	fn LiteralAndStar() {
		assert!(Fn("package.json", "package.json"));

		assert!(!Fn("package.json", "package.json.bak"));

		assert!(Fn("*.json", "package.json"));

		assert!(Fn("*.json", ".json"));

		assert!(!Fn("*.json", "package.json.bak"));

		assert!(Fn("a*b*c", "axxbyyc"));

		assert!(Fn("*", "anything"));

		assert!(Fn("a*b", "ab"));
	}

	/// Asserts `?` consumes exactly one character and never zero or two.
	#[test]
	fn QuestionMarkMatchesExactlyOneCharacter() {
		assert!(Fn("?.json", "a.json"));

		assert!(!Fn("?.json", ".json"));

		assert!(!Fn("?.json", "ab.json"));

		assert!(Fn("a?c", "abc"));

		assert!(!Fn("a?c", "ac"));

		assert!(!Fn("a?c", "abbc"));

		assert!(Fn("??", "ab"));

		assert!(!Fn("??", "a"));

		assert!(!Fn("??", "abc"));

		assert!(Fn("*.?", "file.c"));

		assert!(!Fn("*.?", "file.css"));

		assert!(Fn("file-??.txt", "file-01.txt"));

		assert!(!Fn("file-??.txt", "file-1.txt"));
	}

	/// Asserts backslash escapes make glob characters literal.
	#[test]
	fn EscapesMatchGlobCharactersLiterally() {
		assert!(Fn("a\\*b", "a*b"));

		assert!(!Fn("a\\*b", "axb"));

		assert!(Fn("a\\?b", "a?b"));

		assert!(!Fn("a\\?b", "axb"));

		assert!(Fn("a\\\\b", "a\\b"));

		assert!(!Fn("a\\\\b", "ab"));
	}

	/// Asserts `?` counts Unicode characters rather than UTF-8 bytes.
	#[test]
	fn QuestionMarkCountsUnicodeCharactersNotBytes() {
		assert!(Fn("?.txt", "é.txt"));

		assert!(Fn("??.txt", "éé.txt"));
	}
}

//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SingleSegmentMatch: single-segment glob
//!
//! ## Contract
//!
//! - `Fn(Pattern: &str, Segment: &str) -> bool`: `*` matches any sequence of
//!   characters (including none), `?` matches exactly one character, and `\`
//!   escapes the following `*`, `?` or `\` so it is matched literally. Patterns
//!   without `*`, `?` or `\` compare literally.
//! - Refuses a pattern that cannot consume the whole segment by returning
//!   `false` (mechanism: anchored backtracking over `*`).
//!
//! ## Limits
//!
//! - Does not support character classes (`[abc]`) or brace alternation
//!   (`{a,b}`).
//! - Never matches across `/`: callers split the path into segments first.

/// Matches one path segment against a glob pattern.
pub(crate) fn Fn(Pattern:&str, Segment:&str) -> bool {
	if Pattern == "*" {
		return true;
	}

	if !Pattern.contains('*')
		&& !Pattern.contains('?')
		&& !Pattern.contains('\\')
	{
		return Pattern == Segment;
	}

	// Anchored wildcard match with `*` backtracking. Operates on characters so
	// `?` consumes exactly one Unicode scalar value, not one UTF-8 byte.
	let PatternChars:Vec<char> = Pattern.chars().collect();

	let SegmentChars:Vec<char> = Segment.chars().collect();

	let (mut PatternIndex, mut SegmentIndex) = (0usize, 0usize);

	// Pattern index after the most recent `*` and the segment position that
	// star is currently assumed to end at. A mismatch resumes from here with
	// the star consuming one more character.
	let mut StarPatternIndex:Option<usize> = None;

	let mut StarSegmentIndex = 0usize;

	while SegmentIndex < SegmentChars.len() {
		if PatternIndex < PatternChars.len() {
			let Token = PatternChars[PatternIndex];

			if Token == '\\' && PatternIndex + 1 < PatternChars.len() {
				if SegmentChars[SegmentIndex] == PatternChars[PatternIndex + 1]
				{
					PatternIndex += 2;

					SegmentIndex += 1;

					continue;
				}
			} else if Token == '?' {
				PatternIndex += 1;

				SegmentIndex += 1;

				continue;
			} else if Token == '*' {
				// Collapse consecutive stars; they are one wildcard.
				while PatternIndex < PatternChars.len()
					&& PatternChars[PatternIndex] == '*'
				{
					PatternIndex += 1;
				}

				StarPatternIndex = Some(PatternIndex);

				StarSegmentIndex = SegmentIndex;

				continue;
			} else if Token == SegmentChars[SegmentIndex] {
				PatternIndex += 1;

				SegmentIndex += 1;

				continue;
			}
		}

		let Some(StarPattern) = StarPatternIndex else {
			return false;
		};

		StarSegmentIndex += 1;

		SegmentIndex = StarSegmentIndex;

		PatternIndex = StarPattern;
	}

	// The segment is consumed; only trailing stars may remain in the pattern.
	while PatternIndex < PatternChars.len() && PatternChars[PatternIndex] == '*'
	{
		PatternIndex += 1;
	}

	PatternIndex == PatternChars.len()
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

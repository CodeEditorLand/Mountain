//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::PatternMatchesAnyEntry: workspace glob predicate
//!
//! ## Contract
//!
//! - `Fn(Pattern: &str, Entries: &[String]) -> bool`: true when any entry
//!   matches the pattern exactly (no glob characters) or segment-wise with `*`,
//!   `**` and `?` (`\` escapes a glob character within a segment).
//! - `MUST` match case-sensitively.
//! - Refuses unmatched entries with `false` (mechanism: `any`).
//!
//! ## Limits
//!
//! - Does not normalize path separators; callers provide `/`-separated entries.
//! - Does not support character classes (`[abc]`) or brace alternation
//!   (`{a,b}`).

/// Returns true when any entry matches the `workspaceContains:` pattern.
pub(crate) fn Fn(Pattern:&str, Entries:&[String]) -> bool {

	if !(Pattern.contains('*')
		|| Pattern.contains('?')
		|| Pattern.contains('\\'))

	{
		return Entries.iter().any(|E| E == Pattern);
	}

	let PatternSegments:Vec<&str> = Pattern.split('/').collect();

	Entries.iter().any(|E| {
		Hosted::Glob::Match_Segments::Fn(
			&PatternSegments,

			&E.split('/').collect::<Vec<_>>(),
		)
	})
}

/// Proves `?`, `**` and escaped glob characters match through the entry list.
#[cfg(test)]
mod Tests {
	use super::Fn;

	fn Entries() -> Vec<String> {
		vec![
			"src/main.rs".to_string(),

			"package.json".to_string(),

			"docs/a.md".to_string(),

			"a*b.txt".to_string(),
		]
	}

	/// Asserts `?` and `**` select the expected entries.
	#[test]
	fn QuestionMarkAndDoubleStarPatterns() {
		let Entries = Entries();

		assert!(Fn("src/????.rs", &Entries));

		assert!(!Fn("src/???.rs", &Entries));

		assert!(Fn("**/*.rs", &Entries));

		assert!(Fn("**/main.rs", &Entries));

		assert!(Fn("*.json", &Entries));

		assert!(!Fn("*.md", &Entries));

		assert!(Fn("docs/**", &Entries));

		assert!(Fn("package.jso?", &Entries));

		assert!(!Fn("package.jso??", &Entries));

		assert!(Fn("a\\*b.txt", &Entries));

		// `?` matches any one character, including a literal `*` in the entry.
		assert!(Fn("a?b.txt", &Entries));

		assert!(!Fn("a\\*b.md", &Entries));
	}
}

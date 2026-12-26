//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SegmentMatch: path segment matcher
//!
//! ## Contract
//!
//! - `Fn(Pattern: &[&str], Entry: &[&str]) -> bool`: recursively matches path
//!   segments; `**` consumes zero or more segments, other segments delegate to
//!   `SingleSegmentMatch`, and an empty pattern matches only an empty entry.
//! - Refuses non-matching segments with `false` (mechanism: recursive `bool`).
//!
//! ## Limits
//!
//! - Does not bound recursion; patterns and entries are expected to be short.
//! - Single-segment wildcards (`*`, `?`, `\` escapes) are owned by
//!   `SingleSegmentMatch`; `**` is the only multi-segment wildcard.

/// Matches path segments against a `workspaceContains:` pattern.
pub(crate) fn Fn(Pattern:&[&str], Entry:&[&str]) -> bool {
	if Pattern.is_empty() {
		return Entry.is_empty();
	}

	let Head = Pattern[0];

	if Head == "**" {
		// `**` matches zero or more segments. Try consuming 0..=entry.len().
		for Consumed in 0..=Entry.len() {
			if Fn(&Pattern[1..], &Entry[Consumed..]) {
				return true;
			}
		}

		return false;
	}

	if Entry.is_empty() {
		return false;
	}

	if super::SingleSegmentMatch::Fn(Head, Entry[0]) {
		return Fn(&Pattern[1..], &Entry[1..]);
	}

	false
}

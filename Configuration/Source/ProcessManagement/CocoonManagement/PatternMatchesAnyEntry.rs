//! # Mountain::ProcessManagement::CocoonManagement::PatternMatchesAnyEntry: workspace glob predicate
//!
//! ## Contract
//!
//! - `Fn(Pattern: &str, Entries: &[String]) -> bool`: true when any entry
//!   matches the pattern exactly (no wildcard) or segment-wise with `*`/`**`.
//! - `MUST` match case-sensitively.
//! - Refuses unmatched entries with `false` (mechanism: `any`).
//!
//! ## Limits
//!
//! - Does not implement `?` as a single-character wildcard.
//! - Does not normalize path separators; callers provide `/`-separated entries.

/// Returns true when any entry matches the `workspaceContains:` pattern.
pub(crate) fn Fn(Pattern:&str, Entries:&[String]) -> bool {
	let HasWildcard = Pattern.contains('*') || Pattern.contains('?');

	if !HasWildcard {
		return Entries.iter().any(|E| E == Pattern);
	}

	let PatternSegments:Vec<&str> = Pattern.split('/').collect();

	Entries.iter().any(|E| {
		super::SegmentMatch::Fn(
			&PatternSegments,
			&E.split('/').collect::<Vec<_>>(),
		)
	})
}

//! # Mountain::ProcessManagement::CocoonManagement::PatternMatchesAnyEntry
//!
//! ## What this is
//!
//! Small glob matcher scoped to VS Code `workspaceContains:` syntax: literal
//! paths, `*` (one segment) and `**` (zero or more segments), case-sensitive
//! per the VS Code spec.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure predicate.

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

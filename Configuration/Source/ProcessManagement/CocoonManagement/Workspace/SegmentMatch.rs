//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SegmentMatch: path segment matcher
//!
//! ## Contract
//!
//! - `Fn(Pattern: &[&str], Entry: &[&str]) -> bool`: matches path segments;
//!   `**` consumes zero or more segments, other segments use the escape-aware
//!   single-segment matcher, and an empty pattern matches only an empty entry.
//! - Delegates to `Hosted::Glob::Match_Segments::Fn`; refuses non-matching
//!   segments with `false`.
//!
//! ## Limits
//!
//! - Single-segment wildcards (`*`, `?`, `\` escapes) are owned by
//!   `Hosted::Glob::Match_Escaped`; `**` is the only multi-segment wildcard.

/// Matches path segments against a `workspaceContains:` pattern.
pub(crate) fn Fn(Pattern: &[&str], Entry: &[&str]) -> bool {
	Hosted::Glob::Match_Segments::Fn(Pattern, Entry)
}

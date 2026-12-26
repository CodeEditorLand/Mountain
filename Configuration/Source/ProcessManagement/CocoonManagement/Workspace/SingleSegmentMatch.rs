//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SingleSegmentMatch: single-segment glob
//!
//! ## Contract
//!
//! - `Fn(Pattern: &str, Segment: &str) -> bool`: `*` matches any segment;
//!   patterns without glob characters compare literally; otherwise checks
//!   `*`-separated fragments in order with start and end anchors.
//! - Refuses `?` as a wildcard and treats it as a literal character (mechanism:
//!   fragment matching).
//!
//! ## Limits
//!
//! - Does not treat `?` as a single-character wildcard.
//! - Does not support escaping `*`.

/// Matches one path segment against a glob fragment.
pub(crate) fn Fn(Pattern:&str, Segment:&str) -> bool {

	if Pattern == "*" {
		return true;
	}

	if !Pattern.contains('*') && !Pattern.contains('?') {
		return Pattern == Segment;
	}

	// Minimal star-glob on a single segment: split by '*' and check each
	// fragment appears in order. `?` is treated literally, not as a wildcard.
	let Fragments:Vec<&str> = Pattern.split('*').collect();

	let mut Cursor = 0usize;

	for (Index, Fragment) in Fragments.iter().enumerate() {
		if Fragment.is_empty() {
			continue;
		}

		if Index == 0 {
			if !Segment[Cursor..].starts_with(Fragment) {
				return false;
			}

			Cursor += Fragment.len();

			continue;
		}

		match Segment[Cursor..].find(Fragment) {
			Some(Offset) => Cursor += Offset + Fragment.len(),

			None => return false,
		}
	}

	match Fragments.last() {
		Some(Last) => {
			if !Last.is_empty() {
				return Segment.ends_with(Last);
			}
		},

		_ => {},
	}

	true
}

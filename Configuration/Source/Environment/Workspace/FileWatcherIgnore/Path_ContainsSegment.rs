//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::Path_ContainsSegment: fn

/// Match a `/seg1/seg2` substring as a complete path segment so
/// `target` matches `/target/...` but not `/get-target-info/...`.
/// Slashes are platform-agnostic - matches both `/` and `\`. A
/// needle that itself contains a slash (`".git/objects"`) is
/// matched as a literal substring with leading-slash gating.
pub(crate) fn Fn(Path:&str, Needle:&str) -> bool {

	if Needle.contains('/') || Needle.contains('\\') {
		// Composite needle - look for it as a substring with at
		// least one path-separator immediately before it (or at
		// the start of the path).
		let Bytes = Path.as_bytes();

		let NeedleBytes = Needle.as_bytes();

		let mut Start = 0;

		while let Some(Hit) = Path[Start..].find(Needle) {
			let Index = Start + Hit;

			if (Index == 0 || matches!(Bytes[Index - 1], b'/' | b'\\'))

				&& (match Bytes.get(Index + NeedleBytes.len()) {
					None => true,

					Some(b) => matches!(*b, b'/' | b'\\'),
				}) {
				return true;
			}

			Start = Index + 1;
		}

		return false;
	}

	Path.split(|C| C == '/' || C == '\\').any(|Segment| Segment == Needle)
}

use std::sync::OnceLock;

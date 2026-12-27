//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::Path_ContainsSegment: leaf

/// Match a `/seg1/seg2` substring as a complete path segment so
/// `target` matches `/target/...` but not `/get-target-info/...`.
/// Slashes are platform-agnostic - matches both `/` and `\`. A
/// needle that itself contains a slash (`".git/objects"`) is
/// matched as a literal substring with leading-slash gating.
///
/// On Windows matching is ASCII case-insensitive, mirroring the
/// case-insensitive filesystem the watcher observes.
pub(crate) fn Fn(Path:&str, Needle:&str) -> bool {
	let IgnoreCase = Hosted::Platform::Is_Windows::Const;

	let Composite = |Path:&str, Needle:&str| -> bool {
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

		false
	};

	if Needle.contains('/') || Needle.contains('\\') {
		let Path = Hosted::Path::Slash::Fn(Path);

		let Needle = Hosted::Path::Slash::Fn(Needle);

		if IgnoreCase {
			Composite(&Path.to_ascii_lowercase(), &Needle.to_ascii_lowercase())
		} else {
			Composite(&Path, &Needle)
		}
	} else {
		Path.split(|C| C == '/' || C == '\\').any(|Segment| {
			if IgnoreCase {
				Segment.eq_ignore_ascii_case(Needle)
			} else {
				Segment == Needle
			}
		})
	}
}

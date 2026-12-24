//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::Fn: fn

/// `true` when the path should be silently dropped before any
/// IPC traffic is emitted. Implementation is a single linear
/// scan over the string - tested against `git/.git/objects/...`,
/// `Target/debug/build/.../foo.rcgu.o`, and
/// `node_modules/.bin/...`. Worst case is on every event so we
/// keep this allocation-free.
pub fn Fn(Path:&str) -> bool {
	let Segments = IgnoreSegments::Fn();

	if Segments.is_empty() {
		return false;
	}

	for Needle in Segments {
		if Path_ContainsSegment::Fn(Path, Needle) {
			return true;
		}
	}

	false
}

use std::sync::OnceLock;
use super::IgnoreSegments;
use super::Path_ContainsSegment;

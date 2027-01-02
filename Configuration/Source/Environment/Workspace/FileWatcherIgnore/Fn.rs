//! # LibraryMountain::Environment::Workspace::FileWatcherIgnore::Fn: `true` when the path should be silently dropped before any IPC traffic is emitted

/// `true` when the path should be silently dropped before any
/// IPC traffic is emitted. The boundary matcher is the shared
/// `Hosted::Watch::Ignore::Fn_Owned`; this module only supplies the active
/// segment list (default segments or the `WatchIgnore` override).
pub fn Fn(Path: &str) -> bool {
	let Segments = IgnoreSegments::Fn();

	Hosted::Watch::Ignore::Fn_Owned(
		std::path::Path::new(Path),
		Segments.as_slice(),
	)
}

use super::IgnoreSegments;

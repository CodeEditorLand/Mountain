//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageIsUsed::Normalize: normalize a path for comparison

/// Normalize a path for comparison: Windows paths are lowercased and use `/`.
#[cfg(windows)]
pub(super) fn Fn(Path: &Path) -> String {
	Spatial::Path::Slash::Fn(&Path.to_string_lossy()).to_lowercase()
}

/// Normalize a path for comparison: Unix paths are case-sensitive.
#[cfg(not(windows))]
pub(super) fn Fn(Path: &Path) -> String { Path.to_string_lossy().into_owned() }

use std::path::Path;

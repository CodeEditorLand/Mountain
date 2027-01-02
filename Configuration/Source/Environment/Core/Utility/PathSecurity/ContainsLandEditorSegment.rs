//! # LibraryMountain::Environment::Core::Utility::PathSecurity::ContainsLandEditorSegment: true when `path` contains a path component whose name starts with `Common::Probe::Root::Segment::SegmentPrefix::Const`

/// True when `path` contains a path component whose name starts with
/// `Common::Probe::Root::Segment::SegmentPrefix::Const`. Used to tighten the
/// Application-Support / XDG checks so we only trust directories that Land
/// itself provisioned, not every file under `$HOME/Library/Application
/// Support`.
pub(crate) fn Fn(path: &Path) -> bool {
	path.components().any(|Component| {
		Component
			.as_os_str()
			.to_str()
			.map(|Name| {
				Name.starts_with(
					Common::Probe::Root::Segment::SegmentPrefix::Const,
				)
			})
			.unwrap_or(false)
	})
}

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

//! # LibraryMountain::Environment::Core::Utility::PathSecurity::ContainsLandEditorSegment: fn

use std::path::{Path, PathBuf};
use Common::Error::Common as Error_Common;
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	dev_log,
};

/// True when `path` contains a path component whose name starts with
/// `Common::Probe::Root::Segment::SegmentPrefix::Const`. Used to tighten the
/// Application-Support / XDG checks so we only trust directories that Land
/// itself provisioned, not every file under `$HOME/Library/Application
/// Support`.
pub(super) fn Fn(path:&Path) -> bool {
	path.components().any(|Component| {
		Component
			.as_os_str()
			.to_str()
			.map(|Name| Name.starts_with(Common::Probe::Root::Segment::SegmentPrefix::Const))
			.unwrap_or(false)
	})
}

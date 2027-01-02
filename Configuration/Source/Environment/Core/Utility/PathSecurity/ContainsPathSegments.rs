//! # LibraryMountain::Environment::Core::Utility::PathSecurity::ContainsPathSegments: true when every element of `segments` appears in order as consecutive path components of `path`

/// True when every element of `segments` appears in order as consecutive
/// path components of `path`. Used to match Sky / Dependency extension
/// roots regardless of which relative-path prefix the scanner used.
pub(crate) fn Fn(path: &Path, segments: &[&str]) -> bool {
	let Names: Vec<&str> =
		path.components().filter_map(|C| C.as_os_str().to_str()).collect();

	if segments.is_empty() || Names.len() < segments.len() {
		return false;
	}

	Names
		.windows(segments.len())
		.any(|Window| Window.iter().zip(segments.iter()).all(|(A, B)| A == B))
}

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};

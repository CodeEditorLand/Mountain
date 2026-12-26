//! # TrackTest::Support::Model::Root: Mountain's root, from the Lower crate's own location.

/// Mountain's root, from the Lower crate's own location.
pub(crate) fn Fn() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

use std::path::{Path, PathBuf};

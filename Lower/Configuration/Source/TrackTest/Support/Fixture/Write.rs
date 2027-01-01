//! # TrackTest::Support::Fixture::Write: write one fixture file, creating its parents.

/// Write one fixture file, creating its parents.
pub(crate) fn Fn(Path: &Path, Text: &str) {
	match Path.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent)
				.expect("the fixture directory must be creatable");
		},

		None => {},
	}

	std::fs::write(Path, Text).expect("the fixture file must be writable");
}

use std::path::Path;

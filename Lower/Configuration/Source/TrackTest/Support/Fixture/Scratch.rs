//! # TrackTest::Support::Fixture::Scratch: a fresh fixture root, cleared first.

/// A fresh fixture root, cleared first.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("mountain-track-{Name}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("the fixture root must be creatable");

	Root
}

use std::path::PathBuf;

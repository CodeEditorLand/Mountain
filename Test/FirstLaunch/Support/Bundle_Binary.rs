//! # LibraryMountain::Test::FirstLaunch::Support::Bundle_Binary: shared test helper

/// Finds a built Mountain binary, if one exists.
pub fn Fn() -> Option<PathBuf> {

	if let Ok(Path) = std::env::var("MOUNTAIN_APP_BINARY") {
		let Path = PathBuf::from(Path);

		if Path.is_file() {
			return Some(Path);
		}
	}

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Candidates = [
		Root.join(
			"../../Target/debug/bundle/macos/Mountain.app/Contents/MacOS/\
			 Mountain",
		),

		Root.join(
			"Target/debug/bundle/macos/Mountain.app/Contents/MacOS/Mountain",
		),
	];

	Candidates.into_iter().find(|Path| Path.is_file())
}

use std::{
	path::PathBuf,
	process::{Command, Stdio},
	thread::sleep,
	time::{Duration, Instant},
};

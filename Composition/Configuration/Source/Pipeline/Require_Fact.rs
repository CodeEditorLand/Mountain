//! # MountainComposition::Pipeline::Require_Fact: Refuse a missing required fact instead of reusing a stale generated file.

/// Refuse a missing required fact instead of reusing a stale generated file.
///
/// # Errors
///
/// Returns a message naming the absent fact and the generated file it would
/// derive when `At` is not a file.
pub(crate) fn Fn(At: &Path, What: &str, File: &str) -> Result<(), String> {
	match At.is_file() {
		true => Ok(()),

		false => {
			Err(format!(
				"{What} facts absent ({}); cannot derive {File}",
				At.display()
			))
		},
	}
}

use std::path::Path;

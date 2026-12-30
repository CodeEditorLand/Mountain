//! # MountainComposition::Fact::MainThreadOwnership::Require_Fact: Refuse a missing knowledge store instead of reusing a stale generated module

/// Refuse a missing knowledge store instead of reusing a stale generated
/// module.
///
/// # Errors
///
/// Returns a message naming the absent fact when `At` is not a file.
pub fn Fn(At:&Path) -> Result<(), String> {
	crate::Pipeline::Require_Fact::Fn(
		At,
		"MainThread ownership",
		File,
	)
}

use std::path::Path;

use self::Fn as Require_Fact;
use crate::Fact::MainThreadOwnership::File::Const as File;

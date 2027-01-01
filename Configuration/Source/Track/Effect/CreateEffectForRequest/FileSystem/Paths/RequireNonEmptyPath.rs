//! # LibraryMountain::Track::Effect::CreateEffectForRequest::FileSystem::Paths::RequireNonEmptyPath: empty-path validator
//!
//! ## Contract
//!
//! - `Fn(&str, &str) -> Result<(), String>`: returns `Err` with a "resource not
//!   found" message for an empty path.
//!
//! ## Limits
//!
//! - Checks only emptiness; it does not touch the filesystem.

/// Returns Err with a "resource not found" message for an empty path.
/// Consistent with VS Code's FileSystemProvider contract for empty-path probes.
/// Validated before Environment.Require() in all four read/write handlers.
#[inline]
pub(crate) fn Fn(method: &str, path: &str) -> Result<(), String> {
	if path.is_empty() {
		Err(format!("{}: empty path (resource not found)", method))
	} else {
		Ok(())
	}
}

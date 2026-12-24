//! # LibraryMountain::Command::Bootstrap::Commands::PickWorkspaceFolder::WorkspaceFolderParent: folder parent path
//!
//! ## Contract
//!
//! - `Fn(&Url) -> Option<String>`: returns the parent path of a folder URI for
//!   the quick-pick description, or `None` for a top-level path.
//!
//! ## Limits
//!
//! - Uses URI path segments only; does not normalise percent escapes.

use url::Url;

/// Returns the parent path of a folder URI for the quick-pick description.
pub(in crate::Command::Bootstrap) fn Fn(
	URI:&Url,
) -> Option<String> {
	let Trimmed = URI.path().trim_end_matches('/');

	let (Parent, _) = Trimmed.rsplit_once('/')?;

	if Parent.is_empty() { None } else { Some(Parent.to_string()) }
}

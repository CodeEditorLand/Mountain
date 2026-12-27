//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Path: file path
//!
//! ## Contract
//!
//! - `Fn() -> std::path::PathBuf`: returns
//!   `<FiddeeRoot>/workspaces/RecentlyOpened.json`.
//!
//! ## Limits
//!
//! - Pure path composition: does not check that the file or directory exists.
//!
//! Because: `FiddeeRoot` is the single owner of the `~/.fiddee` leaf.

/// Returns `<FiddeeRoot>/workspaces/RecentlyOpened.json`.
pub fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("workspaces")
		.join("RecentlyOpened.json")
}

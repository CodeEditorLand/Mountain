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

/// Persistence schema identifier for the recently-opened record.
pub(crate) const Schema: &str = "recently-opened";

/// Returns `<FiddeeRoot>/workspaces/RecentlyOpened.json`.
///
/// The file is a typed versioned record owned by `Hosted::Persistence`
/// (schema `recently-opened`); legacy bare-map files migrate on read.
pub fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("workspaces")
		.join("RecentlyOpened.json")
}

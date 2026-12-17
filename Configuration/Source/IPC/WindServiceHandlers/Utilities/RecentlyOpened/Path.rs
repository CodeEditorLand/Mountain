//! # Mountain::IPC::WindServiceHandlers::Utilities::RecentlyOpened::Path
//!
//! ## What this is
//!
//! Returns `~/.fiddee/workspaces/RecentlyOpened.json` (via `FiddeeRoot`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure path composition.

pub fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("workspaces")
		.join("RecentlyOpened.json")
}

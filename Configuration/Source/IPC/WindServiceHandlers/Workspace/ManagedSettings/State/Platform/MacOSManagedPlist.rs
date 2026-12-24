//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Platform::MacOSManagedPlist: macOS plist
//!
//! ## Contract
//!
//! - `Const`: macOS managed-preferences file path, read when the user domain
//!   has no key.
//!
//! ## Limits
//!
//! - Private to `State`.

/// macOS managed-preferences file path, read when the user domain has no key.
pub(super) const Const:&str =
	"/Library/Managed Preferences/com.github.copilot.plist";

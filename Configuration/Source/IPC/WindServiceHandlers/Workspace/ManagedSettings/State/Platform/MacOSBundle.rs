//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Platform::MacOSBundle: macOS app id
//!
//! ## Contract
//!
//! - `Const`: macOS CFPreferences application id for GitHub Copilot managed
//!   preferences.
//!
//! ## Limits
//!
//! - Private to `State`.

/// macOS CFPreferences application id for GitHub Copilot managed preferences.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::State) const Const:&str = "com.github.copilot";

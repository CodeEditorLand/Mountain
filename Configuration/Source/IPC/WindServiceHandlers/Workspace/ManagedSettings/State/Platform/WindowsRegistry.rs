//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Platform::WindowsRegistry: Windows key
//!
//! ## Contract
//!
//! - `Const`: Windows registry root for GitHub Copilot policies.
//!
//! ## Limits
//!
//! - Private to `State`.

/// Windows registry root for GitHub Copilot policies.
pub(super) const Const:&str = "HKLM\\SOFTWARE\\Policies\\GitHubCopilot";

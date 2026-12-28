//! # LibraryMountain::ProcessManagement::NodeResolver::Contract::NodeExecutableName: Node binary filename
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: returns `node.exe` on Windows and `node`
//!   elsewhere.
//! - `MUST` select the name at compile time via `cfg!(target_os = "windows")`.
//!
//! ## Limits
//!
//! - Does not check that the binary exists or choose a directory.

/// Returns the platform-specific Node executable filename.
pub fn Fn() -> &'static str {

	if Hosted::Platform::Is_Windows::Const { "node.exe" } else { "node" }
}

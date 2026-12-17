//! # Mountain::ProcessManagement::NodeResolver::NodeExecutableName
//!
//! ## What this is
//!
//! Platform-specific filename for the Node executable: `node.exe` on Windows,
//! `node` elsewhere.
//!
//! ## What it refuses
//!
//! - Nothing at this level: resolved at compile time via `cfg!`.

/// Public entry point for this module.
pub fn Fn() -> &'static str {
	if cfg!(target_os = "windows") { "node.exe" } else { "node" }
}

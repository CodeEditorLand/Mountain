//! # LibraryMountain::Binary::Build::Support::WebviewNative::DevTools_Allowed: debug/inspect DevTools gate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` in debug builds, or when `Inspect`
//!   (`Common::Probe::Diagnostics::Disable::Variable_Inspect::Const`) is
//!   non-empty and not `0`; `false` otherwise (release builds without
//!   `Inspect`).
//!
//! ## Limits
//!
//! - Reads the process environment on every call; callers apply it at window
//!   build time, so changing `Inspect` later does not re-enable DevTools.

/// Whether DevTools may be enabled for a webview.
pub fn Fn() -> bool {

	if cfg!(debug_assertions) {
		return true;
	}

	Hosted::Environment::Read::String(
		Common::Probe::Diagnostics::Disable::Variable_Inspect::Const,
	)
		.map(|Value| {
			let Value = Value.trim();

			!Value.is_empty() && Value != "0"
		})
		.unwrap_or(false)
}

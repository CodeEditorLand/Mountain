//! # Mountain::RPC::Windows: window-management placeholder
//!
//! ## What this is
//!
//! Placeholder for window-management RPC (window/document/webview lifecycle);
//! not yet wired and all exports are `cfg`-gated behind `grove` or `cocoon`.
//!
//! ## What it refuses
//!
//! - Window operations without `grove`/`cocoon`: the type is absent.
/// Window-management service handle.
#[cfg(any(feature = "grove", feature = "cocoon"))]
pub struct Struct;

/// Creates a new `Struct`.
#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Struct {
	pub fn new() -> Self { Struct }
}

#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Default for Struct {
	fn default() -> Self { Self::new() }
}

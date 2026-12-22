//! # LibraryMountain::RPC::Windows: window-management placeholder
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the window-management service handle.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `MUST` be absent unless the `grove` or `cocoon` feature is enabled
//!   (mechanism: `#[cfg(any(feature = "grove", feature = "cocoon"))]` on the
//!   type and both impls).
//!
//! ## Limits
//!
//! - Does not implement window management: the handle is a placeholder with no
//!   window, document or webview lifecycle logic.
//! - Nothing at this level when `grove` and `cocoon` are disabled: the type
//!   does not exist.
/// Window-management service handle.
#[cfg(any(feature = "grove", feature = "cocoon"))]
pub struct Struct;

#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Struct {
	/// Creates a new window-management service handle.
	pub fn new() -> Self { Struct }
}

#[cfg(any(feature = "grove", feature = "cocoon"))]
impl Default for Struct {
	/// Creates a new window-management service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}

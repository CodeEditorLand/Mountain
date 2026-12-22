//! # LibraryMountain::RPC::Terminals: terminal-emulation placeholder
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the terminal-emulation service handle.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `MUST` be absent unless the `terminals` feature is enabled (mechanism:
//!   `#[cfg(feature = "terminals")]` on the type and both impls).
//!
//! ## Limits
//!
//! - Does not implement terminal emulation: the handle is a placeholder with no
//!   PTY or shell integration.
//! - Nothing at this level when `terminals` is disabled: the type does not
//!   exist.
/// Terminal-emulation service handle.
#[cfg(feature = "terminals")]
pub struct Struct;

#[cfg(feature = "terminals")]
impl Struct {
	/// Creates a new terminal-emulation service handle.
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "terminals")]
impl Default for Struct {
	/// Creates a new terminal-emulation service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}

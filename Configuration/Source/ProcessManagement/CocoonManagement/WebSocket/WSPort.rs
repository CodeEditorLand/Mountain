//! # LibraryMountain::ProcessManagement::CocoonManagement::WebSocket::WSPort: read the WebSocket port
//!
//! ## Contract
//!
//! - `Fn() -> u16`: returns the selected Cocoon WebSocket port, or `0` before
//!   `InitializeWsConfig` runs.
//!
//! ## Limits
//!
//! - Returns `0` until the cell is initialized.

/// Returns the selected Cocoon WebSocket port, or `0` before
/// `InitializeWsConfig` runs.
pub fn Fn() -> u16 {

	*super::super::State::CocoonWSPortCell::Const.get().unwrap_or(&0)
}

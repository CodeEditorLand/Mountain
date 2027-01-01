//! # LibraryMountain::ProcessManagement::CocoonManagement::WebSocket::WSSecretHex: read the WebSocket secret
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the Cocoon WebSocket shared secret as a
//!   lowercase hex string, or empty before `InitializeWsConfig` runs.
//!
//! ## Limits
//!
//! - Returns an empty string until the cell is initialized.

/// Returns the Cocoon WebSocket shared secret as a lowercase hex string, or
/// empty before `InitializeWsConfig` runs.
pub fn Fn() -> String {

	M!(super::super::State::CocoonWSSecretCell::Const.get().cloned() |> Default)
}

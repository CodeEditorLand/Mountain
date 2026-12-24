//! # LibraryMountain::ProcessManagement::CocoonManagement::WebSocket: one-time WebSocket config
//!
//! ## Contract
//!
//! - Declares `InitializeWsConfig` (one-time port/secret setup), `WSPort` and
//!   `WSSecretHex` (readers returning `0`/empty before initialization).
//! - `MUST` keep the cells in `State::CocoonWSPortCell` and
//!   `State::CocoonWSSecretCell`; this category only reads and initializes
//!   them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

/// One-time WebSocket port/secret setup.
pub mod InitializeWsConfig;

/// Reads the selected WebSocket port.
pub mod WSPort;

/// Reads the WebSocket shared secret as lowercase hex.
pub mod WSSecretHex;

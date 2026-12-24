//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint: server endpoint values
//!
//! ## Contract
//!
//! - Declares the server endpoint helpers: `Args`, `DataDir`, `FallbackPort`,
//!   `Port` and `URL`.
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

/// Vanilla server command-line arguments.
pub mod Args;

/// Server data directory.
pub mod DataDir;

/// Fallback port when the picker fails.
pub mod FallbackPort;

/// Server port selection.
pub mod Port;

/// Server URL for a port.
pub mod URL;

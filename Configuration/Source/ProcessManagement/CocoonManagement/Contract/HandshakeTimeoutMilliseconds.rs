//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::HandshakeTimeoutMilliseconds: handshake timeout
//!
//! ## Contract
//!
//! - `Const: u64`: timeout in milliseconds for the
//!   `InitializeExtensionHost` handshake request.
//!
//! ## Limits
//!
//! - Milliseconds.

/// Timeout in milliseconds for the `InitializeExtensionHost` handshake
/// request.
pub(in super::super::super) const Const:u64 = 60000;

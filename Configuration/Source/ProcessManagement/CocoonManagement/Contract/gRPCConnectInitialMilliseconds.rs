//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::gRPCConnectInitialMilliseconds: handshake retry delay
//!
//! ## Contract
//!
//! - `Const: u64`: initial delay in milliseconds for the Mountain -> Cocoon
//!   gRPC handshake retry loop.
//!
//! ## Limits
//!
//! - Milliseconds.

/// Initial delay in milliseconds for the Mountain -> Cocoon gRPC handshake
/// retry loop.
pub(crate) const Const: u64 = 200;

//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::GRPCConnectInitialMilliseconds: handshake retry delay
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
pub(in super::super::super) const Const:u64 = 200;

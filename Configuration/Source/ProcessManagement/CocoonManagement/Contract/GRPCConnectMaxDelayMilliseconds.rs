//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::GRPCConnectMaxDelayMilliseconds: handshake retry ceiling
//!
//! ## Contract
//!
//! - `Const: u64`: maximum delay in milliseconds between gRPC handshake retry
//!   attempts.
//!
//! ## Limits
//!
//! - Milliseconds.

/// Maximum delay in milliseconds between gRPC handshake retry attempts.
pub(in super::super::super) const Const:u64 = 2_000;

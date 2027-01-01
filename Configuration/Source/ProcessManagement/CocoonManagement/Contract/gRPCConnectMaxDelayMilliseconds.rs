//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::gRPCConnectMaxDelayMilliseconds: handshake retry ceiling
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
pub(crate) const Const: u64 = 2_000;

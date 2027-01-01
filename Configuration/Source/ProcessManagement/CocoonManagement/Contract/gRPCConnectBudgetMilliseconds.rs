//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::gRPCConnectBudgetMilliseconds: handshake budget
//!
//! ## Contract
//!
//! - `Const: u64`: total budget in milliseconds for the Mountain -> Cocoon gRPC
//!   handshake retry loop.
//!
//! ## Limits
//!
//! - Milliseconds.

/// Total budget in milliseconds for the Mountain -> Cocoon gRPC handshake
/// retry loop.
pub(crate) const Const: u64 = 30_000;

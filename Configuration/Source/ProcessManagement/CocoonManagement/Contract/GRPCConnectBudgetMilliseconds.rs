//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::GRPCConnectBudgetMilliseconds: handshake budget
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
pub(in super::super::super) const Const:u64 = 30_000;

//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::CocoongRPCPort: Cocoon gRPC port
//!
//! ## Contract
//!
//! - `Const: u16`: the Cocoon gRPC port; `NetworkCocoonPort` overrides the
//!   50052 default at compile time so parallel sessions can pick distinct ports
//!   without editing code.
//!
//! ## Limits
//!
//! - Compile-time value; `Vine::Policy::Endpoint::CocoonPort::Const` supplies
//!   the default.

/// The Cocoon gRPC port; `NetworkCocoonPort` overrides the 50052 default at
/// compile time so parallel sessions can pick distinct ports without editing
/// code.
pub(crate) const Const: u16 = Port::Fn(
	option_env!("NetworkCocoonPort"),
	Vine::Policy::Endpoint::CocoonPort::Const,
);

use super::Port;

//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::MountaingRPCPort: Mountain gRPC port
//!
//! ## Contract
//!
//! - `Const: u16`: the Mountain gRPC port; `NetworkMountainPort` overrides the
//!   50051 default at compile time.
//!
//! ## Limits
//!
//! - Compile-time value; `Vine::Policy::Endpoint::MountainPort::Const` supplies
//!   the default.

/// The Mountain gRPC port; `NetworkMountainPort` overrides the 50051 default
/// at compile time.
pub(crate) const Const:u16 = Port::Fn(
	option_env!("NetworkMountainPort"),

	Vine::Policy::Endpoint::MountainPort::Const,
);

use super::Port;

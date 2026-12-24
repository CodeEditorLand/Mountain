//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::MountainGRPCPort: Mountain gRPC port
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

use super::Port;

/// The Mountain gRPC port; `NetworkMountainPort` overrides the 50051 default
/// at compile time.
pub(in super::super::super) const Const:u16 =
	Port::Fn(option_env!("NetworkMountainPort"), Vine::Policy::Endpoint::MountainPort::Const);

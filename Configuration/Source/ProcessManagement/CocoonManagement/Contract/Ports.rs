//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::Ports: compile-time ports
//!
//! Router for the port parser and the Cocoon/Mountain gRPC ports; each child
//! owns one constant or parser.

/// Compile-time port parser.
#[path = "Port.rs"]
pub mod Port;

/// The Cocoon gRPC port.
#[path = "CocoonGRPCPort.rs"]
pub mod CocoonGRPCPort;

/// The Mountain gRPC port.
#[path = "MountainGRPCPort.rs"]
pub mod MountainGRPCPort;

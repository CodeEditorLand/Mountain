//! # LibraryMountain::Binary::Host::DebugREPL::Config: REPL configuration leaves
//!
//! Router for the environment flag, listener port, bound-port record and boot
//! clock; each child owns one leaf.

/// Boot clock accessor.
#[path = "Booted.rs"]
pub mod Booted;

/// The port the listener actually bound.
#[path = "BoundPort.rs"]
pub mod BoundPort;

/// Whether the research-preview flag is on.
#[path = "Enabled.rs"]
pub mod Enabled;

/// The port to listen on.
#[path = "Port.rs"]
pub mod Port;

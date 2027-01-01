//! # LibraryMountain::Binary::Host::DebugREPL::Port: listener port
//!
//! ## Contract
//!
//! - `Fn() -> u16`: parses `DebugREPLPort`, defaulting to
//!   `Common::Generated::Endpoint::MountainDebugREPL_DefaultPort` (5051) when
//!   unset or unparseable.
//!
//! ## Limits
//!
//! - Reads the process environment each call; no range validation.

/// The port to listen on.
pub(in super::super) fn Fn() -> u16 {

	Hosted::Environment::Read::String("DebugREPLPort")
		.and_then(|Each| Each.parse().ok())
		.unwrap_or(Common::Generated::Endpoint::MountainDebugREPL_DefaultPort)
}

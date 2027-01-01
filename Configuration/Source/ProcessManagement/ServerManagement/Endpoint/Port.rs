//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::Port: server port selection
//!
//! ## Contract
//!
//! - `Fn() -> u16`: selects the vanilla server port (`LandServerPort` or a free
//!   port).
//!
//! ## Limits
//!
//! - Falls back to `FallbackPort::Const` when the picker fails.

/// Selects the vanilla server port (`LandServerPort` or a free port).
pub fn Fn() -> u16 {

	if let Some(Text) = Hosted::Environment::Read::String("LandServerPort") {
		if let Ok(Parsed) = Text.trim().parse::<u16>() {
			if Parsed > 0 {
				return Parsed;
			}
		}
	}

	portpicker::pick_unused_port().unwrap_or(FallbackPort::Const)
}

use super::FallbackPort;

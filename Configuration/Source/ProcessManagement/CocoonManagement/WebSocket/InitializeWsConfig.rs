//! # LibraryMountain::ProcessManagement::CocoonManagement::WebSocket::InitializeWsConfig: one-time WebSocket config
//!
//! ## Contract
//!
//! - `Fn()`: picks an unused WebSocket port and generates a 32-byte hex secret
//!   once for this process; later calls leave both cells unchanged.
//!
//! ## Limits
//!
//! - A failed port pick stores `0`; the secret is generated with `rand`.

/// Picks an unused WebSocket port and generates a 32-byte hex secret once for
/// this process; later calls leave both cells unchanged.
pub(in super::super) fn Fn() {
	super::CocoonWSPortCell::Const
		.get_or_init(|| portpicker::pick_unused_port().unwrap_or(0));

	super::CocoonWSSecretCell::Const.get_or_init(|| {
		// Generate 32 random bytes as hex string.
		use std::fmt::Write;

		let Bytes:[u8; 32] = rand::random();

		Bytes.iter().fold(String::new(), |mut S, B| {
			write!(S, "{:02x}", B).ok();

			S
		})
	});
}

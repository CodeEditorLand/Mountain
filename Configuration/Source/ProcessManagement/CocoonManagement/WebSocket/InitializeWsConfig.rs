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
pub(crate) fn Fn() {

	super::super::State::CocoonWSPortCell::Const
		.get_or_init(|| portpicker::pick_unused_port().unwrap_or(0));

	super::super::State::CocoonWSSecretCell::Const.get_or_init(|| {
		let Bytes:[u8; 32] = rand::random();

		// Generate 32 random bytes as hex string.
		use std::fmt::Write;

		Bytes.iter().fold(String::new(), |mut S, B| {
			write!(S, "{:02x}", B).ok();

			S
		})
	});
}

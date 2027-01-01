//! # LibraryMountain::IPC::Cancellation::State::ChannelOf: session prefix
//!
//! ## Contract
//!
//! - `Fn(ID) -> String`: derives the session a correlation id belongs to: the
//!   sender mints `wind-<salt>-<n>` and `sky-<salt>-<n>`; the prefix is the
//!   only channel marker available on the invoke path, which carries no channel
//!   of its own. An unrecognised id yields `""`, which makes the envelope's
//!   channel guard fall back to matching on the id alone.
//!
//! ## Limits
//!
//! - Only `wind` and `sky` prefixes are recognised.

/// Derive the session a correlation id belongs to.
///
/// The sender mints `wind-<salt>-<n>` and `sky-<salt>-<n>`; the prefix is the
/// only channel marker available on the invoke path, which carries no channel
/// of its own. An unrecognised id yields `""`, which makes the envelope's
/// channel guard fall back to matching on the id alone.
pub(in crate::IPC::Cancellation) fn Fn(ID: &str) -> String {
	match ID.split('-').next() {
		Some("wind") => "wind".to_string(),

		Some("sky") => "sky".to_string(),

		_ => String::new(),
	}
}

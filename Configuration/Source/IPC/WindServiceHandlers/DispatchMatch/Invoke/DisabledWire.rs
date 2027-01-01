//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::DisabledWire: typed disabled-wire lookup
//!
//! ## Contract
//!
//! - `Reason(Wire) -> Option<&'static str>`: the typed disable reason for a
//!   `Common::IPC::Channel::Route::DisabledWire` row, or `None` when the wire
//!   has a Mountain owner.
//! - `Acknowledge(Wire) -> Option<Result<Value, String>>`: the typed
//!   `Discard::Ack` acknowledgement carrying the row's reason, or `None` for a
//!   served wire.
//! - `MUST` read the single `Route::DisabledWire::Const` table, never a hand
//!   wire list; a row replaces the hand no-op dispatch arm.
//!
//! ## Limits
//!
//! - Classifies only; the dispatcher checks it after the high-frequency fast
//!   path and skips a family whose configured tier routes to Node so the Echo
//!   tier gate forwards that family to Cocoon first.

/// The typed disable reason for a disabled wire, or `None`.
pub fn Reason(Wire: &str) -> Option<&'static str> {
	Common::IPC::Channel::Route::DisabledWire::Const
		.iter()
		.find(|(Name, _)| *Name == Wire)
		.map(|(_, Reason)| *Reason)
}

/// The typed null acknowledgement for a disabled wire, or `None`.
pub fn Acknowledge(Wire: &str) -> Option<Result<Value, String>> {
	Reason(Wire).map(|Reason| {
		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(Reason),
		)
	})
}

use serde_json::Value;

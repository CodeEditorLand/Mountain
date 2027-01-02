//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::DisabledWire: typed disabled-wire lookup
//!
//! ## Contract
//!
//! - `Reason(Wire) -> Option<&'static str>`: the typed disable reason for a
//!   `Common::IPC::Descriptor::Route::DisabledWire` row, or `None` when the
//!   wire has a Mountain owner.
//! - `Acknowledge(Wire) -> Option<Result<Value, String>>`: the typed
//!   `Discard::Ack` acknowledgement carrying the row's reason, or `None` for a
//!   served wire.
//! - `MUST` read the canonical `Common::IPC::Descriptor::Table::Rows()`
//!   disabled-wire rows, never a hand wire list; a row replaces the hand no-op
//!   dispatch arm.
//!
//! ## Limits
//!
//! - Classifies only; the dispatcher checks it after the high-frequency fast
//!   path and skips a family whose configured tier routes to Node so the Echo
//!   tier gate forwards that family to Cocoon first.

/// The typed disable reason for a disabled wire, or `None`.
pub fn Reason(Wire: &str) -> Option<&'static str> {
	Common::IPC::Descriptor::Table::Rows()
		.iter()
		.find_map(|Row| match Row.Route {
			Some(Common::IPC::Descriptor::Route::DisabledWire {
				Wire: Disabled,
				Reason,
			}) if Disabled == Wire => Some(Reason),

			_ => None,
		})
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

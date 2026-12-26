//! # LibraryMountain::Vine::Client::Dispatch::PublishNotificationFromMux: mux notification fan-out
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>)`: delegates to
//!   `Vine::Client::Dispatch::PublishNotification::Fn` with direction
//!   `Outbound`, so multiplexer-received notifications fan out on Vine's
//!   broadcast channel like every other outgoing frame.
//! - `MUST` keep the same broadcast semantics as `PublishNotification` (fresh
//!   sequence, timestamp, dropped when no receiver).
//!
//! ## Limits
//!
//! - Does not read from the multiplexer itself; the multiplexer calls this
//!   after decoding a frame.
//! - Does not report dropped frames or lagging subscribers.

/// Publishes one multiplexer notification frame on Vine's broadcast channel.
pub(crate) fn Fn(SideCarIdentifier:&str, Method:&str, Parameters:&Value) {

	super::PublishNotification::Fn(SideCarIdentifier, Method, Parameters);
}

use serde_json::Value;

//! # Mountain::Vine::Client::PublishNotificationFromMux: no-op mux stub
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>) -> ()`: accepts the
//!   arguments and returns without publishing.
//! - `MUST NOT` have an effect: the body is empty.
//!
//! ## Limits
//!
//! - Does not delegate to a Vine multiplexer; notifications fan out through the
//!   canonical Vine broadcast owned by the Vine crate.
//! - Nothing in Mountain calls this function; it is kept only for path
//!   compatibility.

use serde_json::Value;

/// Accepts multiplexer notification arguments and does nothing.
pub(crate) fn Fn(_SideCarIdentifier:&str, _Method:&str, _Parameters:&Value) {}

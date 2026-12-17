//! # Mountain::Vine::Client::PublishNotificationFromMux: dead fan-out path
//!
//! ## What this is
//!
//! Legacy multiplexer fan-out stub: Mountain's `Multiplexer` is the
//! `Vine::Multiplexer::Multiplexer` type alias, so notifications fan out
//! through Vine's own broadcast; nothing calls this function.
//!
//! ## What it refuses
//!
//! - Any effect: it is a no-op kept only for path compatibility.

use serde_json::Value;

pub(crate) fn Fn(_SideCarIdentifier:&str, _Method:&str, _Parameters:&Value) {}

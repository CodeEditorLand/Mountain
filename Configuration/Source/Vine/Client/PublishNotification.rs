//! # Mountain::Vine::Client::PublishNotification: dead fan-out path
//!
//! ## What this is
//!
//! Legacy internal fan-out stub: Mountain's active `SendNotification` delegates
//! to `Vine::Client::SendNotification::Fn`, which fans out through Vine's own
//! broadcast; nothing calls this function.
//!
//! ## What it refuses
//!
//! - Any effect: it is a no-op kept only for path compatibility.

use serde_json::Value;

/// Public entry point for this module.
pub fn Fn(_SideCarIdentifier:&str, _Method:&str, _Parameters:&Value) {}

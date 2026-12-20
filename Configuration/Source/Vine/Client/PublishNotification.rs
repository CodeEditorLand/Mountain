//! # Mountain::Vine::Client::PublishNotification: no-op fan-out stub
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>) -> ()`: accepts the
//!   arguments and returns without publishing, logging or touching state.
//! - `MUST NOT` have an effect: the body is empty.
//!
//! ## Limits
//!
//! - Does not delegate to `Vine::Client::PublishNotification` (whose signature
//!   also takes a direction) and does not reach broadcast subscribers; callers
//!   needing fan-out use the Vine crate directly.
//! - Nothing in Mountain calls this function; it is kept only for path
//!   compatibility.

use serde_json::Value;

/// Accepts notification arguments and does nothing.
pub fn Fn(_SideCarIdentifier:&str, _Method:&str, _Parameters:&Value) {}

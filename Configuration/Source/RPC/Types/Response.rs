//! # Mountain::RPC::Types::Response: generic response envelope
//!
//! ## What this is
//!
//! Typed response envelope wrapping a single `data` payload.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct.
/// Typed response envelope wrapping a single data payload.
pub struct Struct<T> {
	pub data:T,
}

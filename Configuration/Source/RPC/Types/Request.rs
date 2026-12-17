//! # Mountain::RPC::Types::Request: generic request envelope
//!
//! ## What this is
//!
//! Typed request envelope wrapping a single `data` payload.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct.
/// Typed request envelope wrapping a single data payload.
pub struct Struct<T> {
	pub data:T,
}

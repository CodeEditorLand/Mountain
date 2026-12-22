//! # LibraryMountain::RPC::Types::Request: generic request envelope
//!
//! ## Contract
//!
//! - `Struct<T>`: typed request envelope wrapping a single `data` payload.
//!
//! ## Limits
//!
//! - Does not implement `Debug`, `Clone`, `Serialize` or `Deserialize`.
//! - Does not validate or interpret the payload.
/// Typed request envelope wrapping a single data payload.
pub struct Struct<T> {

	/// Request payload.
	pub data:T,
}

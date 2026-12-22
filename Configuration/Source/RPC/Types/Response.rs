//! # LibraryMountain::RPC::Types::Response: generic response envelope
//!
//! ## Contract
//!
//! - `Struct<T>`: typed response envelope wrapping a single `data` payload.
//!
//! ## Limits
//!
//! - Does not implement `Debug`, `Clone`, `Serialize` or `Deserialize`.
//! - Does not validate or interpret the payload.
/// Typed response envelope wrapping a single data payload.
pub struct Struct<T> {

	/// Response payload.
	pub data:T,
}

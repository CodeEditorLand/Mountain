//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::New_Message_With: append a nonce to a message
//!

/// Appends `Nonce` to `Value` as `"<value>:<nonce>"`.
pub fn Fn(Value:&str, Nonce:&str) -> String {
	format!("{}:{}", Value, Nonce)
}

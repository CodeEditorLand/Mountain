//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Sign_With: base64 HMAC-SHA256 signature

/// Signs `Value` with `Key`, returning standard base64 of the
/// `Hosted::Digest::HMAC` HMAC-SHA256 tag.
pub fn Fn(Key: &[u8], Value: &str) -> String {
	STANDARD.encode(Hosted::Digest::HMAC::Sign(Key, Value.as_bytes()))
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

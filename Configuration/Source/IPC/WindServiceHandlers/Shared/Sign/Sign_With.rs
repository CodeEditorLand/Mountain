//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Sign_With: base64 HMAC-SHA256 signature
//!

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::Hmac_Sha256;

/// Signs `Value` with `Key`, returning standard base64.
pub fn Fn(Key:&[u8], Value:&str) -> String {
	STANDARD.encode(Hmac_Sha256::Fn(Key, Value.as_bytes()))
}

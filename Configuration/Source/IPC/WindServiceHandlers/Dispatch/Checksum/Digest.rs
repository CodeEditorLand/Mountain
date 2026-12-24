//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Checksum::Digest::Fn: Digest
//!

use serde_json::Value;

use sha2::{Digest as _, Sha256};

/// Lowercase hex SHA-256 of `Text`.
pub fn Fn(Text:&str) -> String {
	hex::encode(Sha256::digest(Text.as_bytes()))
}

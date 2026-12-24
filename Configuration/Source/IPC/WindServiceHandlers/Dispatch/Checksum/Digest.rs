//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Checksum::Digest::Fn: Digest
//!

/// Lowercase hex SHA-256 of `Text`.
pub fn Fn(Text:&str) -> String {
	hex::encode(Sha256::digest(Text.as_bytes()))
}

use serde_json::Value;

use sha2::{Digest as _, Sha256};

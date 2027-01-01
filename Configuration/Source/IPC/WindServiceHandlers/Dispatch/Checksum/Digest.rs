//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Checksum::Digest::Fn: Digest

/// Lowercase hex SHA-256 of `Text`.
pub fn Fn(Text: &str) -> String { Hosted::Digest::Bytes::Fn(Text.as_bytes()) }

use serde_json::Value;

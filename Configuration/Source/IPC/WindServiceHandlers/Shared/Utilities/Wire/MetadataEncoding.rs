//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::MetadataEncoding: stat shape
//!
//! ## Contract
//!
//! - `Fn(&std::fs::Metadata) -> Value`: returns VS Code's `IStat` shape `{
//!   type, size, mtime, ctime }` with `type` `1` (file), `2` (directory) or
//!   `64` (symlink), tested symlink-first.
//! - `MUST` emit `type` from the symlink/directory/file test so it matches what
//!   the readdir atoms emit.
//! - `MUST` fall back to `mtime` when `created()` is unavailable.
//!
//! ## Limits
//!
//! - Timestamps are milliseconds since the Unix epoch, `0` when unavailable.
//! - A timestamp before the epoch also reads as `0`.

/// Encodes filesystem metadata as VS Code's `IStat` JSON shape.
pub fn Fn(Metadata:&std::fs::Metadata) -> Value {

	let FileType = if Metadata.is_symlink() {
		64
	} else if Metadata.is_dir() {
		2
	} else {
		1
	};

	let Size = Metadata.len();

	let Mtime = Metadata
		.modified()
		.ok()
		.and_then(|T| T.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	json!({
		"ctime": Metadata
		.created()
		.ok()
		.and_then(|T| T.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|D| D.as_millis() as u64)
		.unwrap_or(Mtime),
		"mtime": Mtime,
		"size": Size,
		"type": FileType
	})
}

use serde_json::{Value, json};

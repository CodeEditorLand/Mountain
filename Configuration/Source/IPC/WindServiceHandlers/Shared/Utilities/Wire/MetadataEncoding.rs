//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::MetadataEncoding: stat shape
//!
//! ## Contract
//!
//! - `Fn(&std::fs::Metadata) -> Value`: returns VS Code's `IStat` shape `{
//!   type, size, mtime, ctime }` with `type` `1` (file), `2` (directory) or
//!   `64` (symlink), tested symlink-first.
//! - `From_Port(&Hosted::File::Port::Metadata::Struct) -> Value`: the same
//!   `IStat` shape encoded from the typed file-operation port metadata.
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

/// Encodes typed file-operation port metadata as VS Code's `IStat` JSON shape.
pub fn From_Port(Metadata:&Hosted::File::Port::Metadata::Struct) -> Value {

	let FileType = if Metadata.Symlink
		|| Metadata.Kind == Hosted::File::Port::Entry_Kind::Enum::Symbolic_Link
	{
		64
	} else if Metadata.Kind == Hosted::File::Port::Entry_Kind::Enum::Directory {
		2
	} else {
		1
	};

	let Mtime = Metadata.Modified_Millis();

	let Ctime = Metadata.Created_Millis();

	json!({
		"ctime": if Ctime == 0 { Mtime } else { Ctime },
		"mtime": Mtime,
		"size": Metadata.Size,
		"type": FileType
	})
}

use serde_json::{Value, json};

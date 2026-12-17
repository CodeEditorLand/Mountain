//! # Mountain::IPC::WindServiceHandlers::Utilities::MetadataEncoding
//!
//! ## What this is
//!
//! Converts `std::fs::Metadata` to VS Code's `IStat` wire shape
//! `{type,size,mtime,ctime}`; the `FileType` bits are VS Code's enum
//! (File=1, Directory=2, SymbolicLink=64), matching what the readdir atoms
//! emit.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unavailable timestamps default to `0` (ctime falls
//!   back to mtime).

use serde_json::{Value, json};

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

	let Ctime = Metadata
		.created()
		.ok()
		.and_then(|T| T.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|D| D.as_millis() as u64)
		.unwrap_or(Mtime);

	json!({
		"type": FileType,
		"size": Size,
		"mtime": Mtime,
		"ctime": Ctime
	})
}

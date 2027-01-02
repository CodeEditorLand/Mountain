//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileStatNative: stats a path without following symlinks and returns VS Code `IStat`
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: stats `Arguments[0]` through the
//!   typed local file-operation port's `Link_Stat` operation (unfollowed) and
//!   returns VS Code's `IStat` shape.
//! - `MUST NOT` follow symlinks (mechanism: `Link_Stat`).
//! - Refuses a missing path (`"Missing file path"`), not-found as `"stat:
//!   <error> resource not found (path: <path>)"`, and other stat failures as
//!   `"Failed to stat file: <error> (path: <path>)"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Benign ENOENT logging is deduplicated per path (`DebugOnce`); the error is
//!   still returned on every call.
//! - Metadata shape belongs to `MetadataEncoding`.

/// Stats a path without following symlinks and returns VS Code `IStat`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or the stat fails.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Path =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing file path")?)?;

	// Per-path stat emits at very high volume during workbench boot
	// (package.json / launch.json / settings.json probes from every
	// extension). Gate to `vfs-verbose`; the ENOENT path retains the
	// `vfs` tag so real misses still surface at the default level.
	if !DevLog::IsBenignEnoent::Fn(&Path) {
		dev_log!("vfs-verbose", "stat: {}", Path);
	}

	let Port = Async::Adapter::New(Local::PortLocal::New());

	let Metadata =
		Port.Link_Stat(std::path::Path::new(&Path)).await.map_err(|E| {
			if DevLog::IsBenignEnoent::Fn(&Path) {
				DevLog::DebugOnce::Fn(
					"vfs",
					&format!("stat-enoent:{}", Path),
					&format!("stat ENOENT (benign): {}", Path),
				);
			} else {
				dev_log!("vfs", "stat ENOENT: {}", Path);
			}

			// Suffix "resource not found" on ENOENT so Wind's file-system
			// error classifier maps this to FileSystemError.FileNotFound
			// rather than FileSystemError.Unknown.
			if matches!(
				&E,
				Hosted::File::Port::Error::PortErrorEnum::Not_Found(_)
			) {
				format!("stat: {} resource not found (path: {})", E, Path)
			} else {
				format!("Failed to stat file: {} (path: {})", E, Path)
			}
		})?;

	if !DevLog::IsBenignEnoent::Fn(&Path) {
		dev_log!(
			"vfs-verbose",
			"stat OK: {} (dir={})",
			Path,
			Metadata.Is_Directory()
		);
	}

	Ok(metadata_to_istat(&Metadata))
}

use serde_json::Value;
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use crate::{
	IPC::{
		DevLog,
		WindServiceHandlers::Shared::Utilities::{
			Path::PathExtraction::Fn::Fn as extract_path_from_arg,
			Wire::MetadataEncoding::From_Port as metadata_to_istat,
		},
	},
	dev_log,
};

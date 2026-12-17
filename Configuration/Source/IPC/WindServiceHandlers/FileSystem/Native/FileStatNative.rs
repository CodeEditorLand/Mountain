//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileStatNative
//!
//! ## What this is
//!
//! Wire method `file:stat`: returns VS Code's `IStat` shape via
//! `metadata_to_istat` using `symlink_metadata` (no symlink following, matching
//! Electron); benign ENOENT probes are squelched via `IsBenignEnoent` +
//! `DebugOnce`.
//!
//! ## What it refuses
//!
//! - Missing path: `"Missing file path"`; not-found and other stat failures:
//!   distinct formatted errors ("resource not found" suffix for the
//!   classifier).

use serde_json::Value;

use crate::{
	IPC::{
		DevLog,
		WindServiceHandlers::Utilities::{
			MetadataEncoding::Fn as metadata_to_istat,
			PathExtraction::Fn as extract_path_from_arg,
		},
	},
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Path =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing file path")?)?;

	// Per-path stat emits at very high volume during workbench boot
	// (package.json / launch.json / settings.json probes from every
	// extension). Gate to `vfs-verbose`; the ENOENT path retains the
	// `vfs` tag so real misses still surface at the default level.
	if !DevLog::IsBenignEnoent::Fn(&Path) {
		dev_log!("vfs-verbose", "stat: {}", Path);
	}

	let Metadata = tokio::fs::symlink_metadata(&Path).await.map_err(|E| {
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
		if E.kind() == std::io::ErrorKind::NotFound {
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
			Metadata.is_dir()
		);
	}

	Ok(metadata_to_istat(&Metadata))
}

//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Path: lockfile path
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: resolves
//!   `<home>/<ProductDataFolderName>/run/<identifier>.single-instance.json`,
//!   falling back to `.fiddee` when the data folder name is empty and returning
//!   `None` when no home directory is known.
//!
//! ## Limits
//!
//! - Does not create the directory or check that the file exists.
//! - Keyed only by the Tauri `Identifier` (`fiddee.editor.binary`), so every
//!   Land Mountain package variant shares this lockfile; a stale lock from one
//!   package can interfere with another. Use `MountainSingleInstance=Off` in
//!   the process environment for isolated concurrent launches.

/// Returns the per-user lockfile path, or `None` when no home directory is
/// known.
pub fn Fn() -> Option<PathBuf> {
	let Home = Hosted::Environment::Home::Platform()?;

	Some(
		Home.join(
			crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("dataFolderName")
				.filter(|Value| !Value.trim().is_empty())
				.unwrap_or_else(|| ".fiddee".to_string()),
		)
		.join("run")
		.join(format!(
			"{}.single-instance.json",

			crate::TauriConfig::Identifier
		)),
	)
}

use std::path::PathBuf;

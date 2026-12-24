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

/// Returns the per-user lockfile path, or `None` when no home directory is
/// known.
pub fn Fn() -> Option<PathBuf> {
	let Home = dirs::home_dir()?;

	let DataFolder = crate::LandFixTier::Resolve("ProductDataFolderName")
		.filter(|Value| !Value.trim().is_empty())
		.unwrap_or_else(|| ".fiddee".to_string());

	Some(Home.join(DataFolder).join("run").join(format!(
		"{}.single-instance.json",
		crate::TauriConfig::Identifier
	)))
}

use std::path::PathBuf;

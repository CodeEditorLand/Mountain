//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::ReadAlias: nvm alias file read
//!
//! ## Contract
//!
//! - `Fn(NvmDirectory, Name) -> Option<String>`: reads
//!   `<NvmDirectory>/alias/<Name>` and returns its trimmed target; an empty
//!   target yields `None`.
//! - Refuses empty names, backslashes, `..` segments and absolute paths so an
//!   alias value cannot read outside `<NVM_DIR>/alias/` (mechanism:
//!   `is_empty`, `starts_with('/')`, `contains('\\')` and `contains("..")`).
//! - Refuses a missing alias file with `None` (mechanism: `Option`/`?`).
//!
//! ## Limits
//!
//! - Reads alias files only from `<NVM_DIR>/alias/`; nvm-windows'
//!   `settings.txt` `path` override is not consulted.

/// Reads one nvm alias file and returns its trimmed target.
///
/// Refuses empty names, backslashes, `..` segments and absolute paths so an
/// alias value cannot read outside `<NVM_DIR>/alias/`.
pub(super) fn Fn(NvmDirectory:&Path, Name:&str) -> Option<String> {

	let Trimmed = Name.trim();

	if Trimmed.is_empty()

		|| Trimmed.starts_with('/')

		|| Trimmed.contains('\\')

		|| Trimmed.contains("..")

	{
		return None;
	}

	let Raw = std::fs::read_to_string(NvmDirectory.join("alias").join(Trimmed))
		.ok()?;

	let Target = Raw.trim();

	if Target.is_empty() { None } else { Some(Target.to_string()) }
}

use std::path::Path;

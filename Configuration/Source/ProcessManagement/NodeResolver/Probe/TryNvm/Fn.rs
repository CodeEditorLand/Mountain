//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm::Fn: nvm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: tries the `Nvm` row
//!   of `Common::Probe::ToolInstall` (`NVM_BIN/<node>`), then walks the
//!   `NvmVersions` row (`$NVM_DIR` or `$HOME/.nvm`, then `versions/node`) and
//!   resolves nvm's `alias/default` chain (`default` -> another alias such as
//!   `lts-iron` -> a version or version prefix) against the installed
//!   `<version>` directories. When the alias is missing or unresolvable it
//!   picks the highest installed version by numeric `major.minor.patch`
//!   ordering (lexicographic tie-break), returning `NodeSource::Nvm`.
//! - `MUST` read its install roots from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::Query::FirstDir::Fn` on
//!   `ToolInstall::Environment::Nvm::Const` and
//!   `ToolInstall::Environment::NvmVersions::Const`).
//! - Refuses missing `NVM_BIN`/`NVM_DIR`/`HOME` or no installed version by
//!   returning `None` (mechanism: `Option`/`?` and `read_dir`).
//!
//! ## Limits
//!
//! - Reads alias files only from `<NVM_DIR>/alias/`; nvm-windows'
//!   `settings.txt` `path` override is not consulted.
//! - An alias chain longer than eight hops is treated as unresolvable and falls
//!   back to the highest installed version.
//! - Prerelease or non-numeric version directory names rank below numeric parts
//!   and are ordered lexicographically.

/// Returns nvm's active Node binary, the installed version selected by
/// `alias/default`, or the highest installed version.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {
	if let Some(ActiveBin) =
		ToolInstall::Query::FirstDir::Fn(ToolInstall::Environment::Nvm::Const)
	{
		let Candidate = ActiveBin.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::ContractResolvedNode {
				Path: Candidate,
				Source: NodeSource::ContractNodeSource::Nvm,
			});
		}
	}

	let VersionsDirectory = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::NvmVersions::Const,
	)?;

	let Entries = std::fs::read_dir(&VersionsDirectory).ok()?;

	let mut Installed: Vec<(String, PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let NodePath = Entry.path().join("bin").join(NodeExecutableName::Fn());

		if !NodePath.exists() {
			continue;
		}

		Installed
			.push((Entry.file_name().to_string_lossy().into_owned(), NodePath));
	}

	if Installed.is_empty() {
		return None;
	}

	let Names: Vec<String> =
		Installed.iter().map(|(Name, _)| Name.clone()).collect();

	// `VersionsDirectory` is `<NVM_DIR>/versions/node`, so the alias files
	// live two parents up in `<NVM_DIR>/alias/`.
	let SelectedByAlias = VersionsDirectory
		.parent()
		.and_then(|Versions| Versions.parent())
		.and_then(|NvmDirectory| DefaultAlias::Fn(NvmDirectory, &Names))
		.and_then(|Name| Installed.iter().position(|(Entry, _)| *Entry == Name))
		.and_then(|Index| Installed.get(Index).cloned());

	(match SelectedByAlias {
		Some(Found) => Some(Found),

		None => {
			Installed.into_iter().max_by(|A, B| CompareVersions::Fn(&A.0, &B.0))
		},
	})
	.map(|(_, Path)| {
		ResolvedNode::ContractResolvedNode {
			Path,
			Source: NodeSource::ContractNodeSource::Nvm,
		}
	})
}

use std::path::PathBuf;

use Common::Probe::ToolInstall;

use super::{CompareVersions, DefaultAlias};
use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

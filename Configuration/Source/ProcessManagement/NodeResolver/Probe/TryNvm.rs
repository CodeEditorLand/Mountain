//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryNvm: nvm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: tries the `Nvm` row of
//!   `Common::Probe::ToolInstall` (`NVM_BIN/<node>`), then walks the
//!   `NvmVersions` row (`$NVM_DIR` or `$HOME/.nvm`, then `versions/node`) and
//!   picks the lexicographically largest `<version>/bin/<node>`, returning
//!   `NodeSource::Nvm`.
//! - `MUST` read its install roots from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::Query::FirstDir::Fn` on
//!   `ToolInstall::Environment::Nvm::Const` and
//!   `ToolInstall::Environment::NvmVersions::Const`).
//! - Refuses missing `NVM_BIN`/`NVM_DIR`/`HOME` or no installed version by
//!   returning `None` (mechanism: `Option`/`?` and `read_dir`).
//!
//! ## Limits
//!
//! - Lexicographic path comparison is only a rough proxy for the latest
//!   version, not semantic version ordering.
//! - Does not read nvm's `default` alias.

use std::path::PathBuf;

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns nvm's active Node binary or the lexicographically largest installed
/// one.
pub fn Fn() -> Option<ResolvedNode::Struct> {
	if let Some(ActiveBin) = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::Nvm::Const,
	) {
		let Candidate = ActiveBin.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::Struct {
				Path:Candidate,
				Source:NodeSource::Enum::Nvm,
			});
		}
	}

	let VersionsDirectory = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::NvmVersions::Const,
	)?;

	let Entries = std::fs::read_dir(&VersionsDirectory).ok()?;

	let mut BestCandidate:Option<PathBuf> = None;

	for Entry in Entries.flatten() {
		let NodePath = Entry.path().join("bin").join(NodeExecutableName::Fn());

		if !NodePath.exists() {
			continue;
		}

		BestCandidate = match BestCandidate {
			Some(Existing) if Existing > NodePath => Some(Existing),

			_ => Some(NodePath),
		};
	}

	BestCandidate
		.map(|Path| ResolvedNode::Struct { Path, Source:NodeSource::Enum::Nvm })
}

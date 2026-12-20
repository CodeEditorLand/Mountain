//! # Mountain::ProcessManagement::NodeResolver::TryNvm: nvm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: tries `NVM_BIN/<node>`, then walks
//!   `$NVM_DIR` (or `$HOME/.nvm`) `versions/node` and picks the
//!   lexicographically largest `<version>/bin/<node>`, returning
//!   `NodeSource::Nvm`.
//! - Refuses missing `NVM_BIN`/`NVM_DIR`/`HOME` or no installed version by
//!   returning `None` (mechanism: `Option`/`?` and `read_dir`).
//!
//! ## Limits
//!
//! - Lexicographic path comparison is only a rough proxy for the latest
//!   version, not semantic version ordering.
//! - Does not read nvm's `default` alias.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns nvm's active Node binary or the lexicographically largest installed
/// one.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	match std::env::var("NVM_BIN") {
		Ok(NvmBin) => {
			let Candidate =
				PathBuf::from(NvmBin).join(NodeExecutableName::Fn());

			if Candidate.exists() {
				return Some(ResolvedNode::Struct {
					Path:Candidate,
					Source:NodeSource::Enum::Nvm,
				});
			}
		},

		Err(_) => {},
	}

	let NvmDir = std::env::var("NVM_DIR").ok().or_else(|| {
		std::env::var("HOME").ok().map(|H| {
			PathBuf::from(H).join(".nvm").to_string_lossy().into_owned()
		})
	})?;

	let VersionsDirectory =
		PathBuf::from(&NvmDir).join("versions").join("node");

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

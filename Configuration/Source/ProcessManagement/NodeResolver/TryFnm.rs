//! # Mountain::ProcessManagement::NodeResolver::TryFnm
//!
//! ## What this is
//!
//! fnm shim lookup: `FNM_MULTISHELL_PATH` (active shell) wins, otherwise probes
//! `~/.local/share/fnm/current/bin` and
//! `~/Library/Caches/fnm_multishells/current/bin` for the node binary,
//! returning `NodeSource::Fnm`.
//!
//! ## What it refuses
//!
//! - No multishell path or shim: returns `None`.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Public entry point for this module.
pub fn Fn() -> Option<ResolvedNode::Struct> {
	match std::env::var("FNM_MULTISHELL_PATH") {
		Ok(Multishell) => {
			let Candidate = PathBuf::from(Multishell)
				.join("bin")
				.join(NodeExecutableName::Fn());

			if Candidate.exists() {
				return Some(ResolvedNode::Struct {
					Path:Candidate,
					Source:NodeSource::Enum::Fnm,
				});
			}
		},

		Err(_) => {},
	}

	let Home = std::env::var("HOME").ok()?;

	for Relative in [
		"/.local/share/fnm/current/bin",
		"/Library/Caches/fnm_multishells/current/bin",
	] {
		let Candidate = PathBuf::from(&Home)
			.join(Relative.trim_start_matches('/'))
			.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::Struct {
				Path:Candidate,
				Source:NodeSource::Enum::Fnm,
			});
		}
	}

	None
}

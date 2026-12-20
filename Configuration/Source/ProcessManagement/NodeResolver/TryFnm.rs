//! # Mountain::ProcessManagement::NodeResolver::TryFnm: fnm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: tries
//!   `FNM_MULTISHELL_PATH/bin/<node>`, then
//!   `$HOME/.local/share/fnm/current/bin/<node>` and
//!   `$HOME/Library/Caches/fnm_multishells/current/bin/<node>`; returns the
//!   first existing candidate with `NodeSource::Fnm`.
//! - Refuses a missing multishell path, missing `HOME`, or missing candidates
//!   by returning `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not invoke fnm or read its version configuration; it checks existence
//!   only.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns the first existing fnm Node binary candidate.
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

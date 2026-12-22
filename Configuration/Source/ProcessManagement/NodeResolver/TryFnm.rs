//! # LibraryMountain::ProcessManagement::NodeResolver::TryFnm: fnm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: tries the `Fnm` rows of
//!   `Common::Probe::ToolInstall` in order - `FNM_MULTISHELL_PATH/bin/<node>`,
//!   then `$HOME/.local/share/fnm/current/bin/<node>` and
//!   `$HOME/Library/Caches/fnm_multishells/current/bin/<node>` - returning the
//!   first existing candidate with `NodeSource::Fnm`.
//! - `MUST` read its candidate directories from `Common::Probe::ToolInstall`,
//!   never a local list (mechanism: `ToolInstall::Rows(ToolInstall::Fnm)`).
//! - Refuses a missing multishell path, missing `HOME`, or missing candidates
//!   by returning `None` (mechanism: `Option` and `exists()`).
//!
//! ## Limits
//!
//! - Does not invoke fnm or read its version configuration; it checks existence
//!   only.

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns the first existing fnm Node binary candidate.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	for Row in ToolInstall::Rows(ToolInstall::Fnm) {
		let Some(Directory) = ToolInstall::Dir(Row) else {
			continue;
		};

		let Candidate = Directory.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::Struct {
				Path:Candidate,
				Source:NodeSource::Enum::Fnm,
			});
		}
	}

	None
}

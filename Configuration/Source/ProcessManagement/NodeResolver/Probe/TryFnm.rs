//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryFnm: fnm Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: tries the `Fnm` rows
//!   of `Common::Probe::ToolInstall` in order -
//!   `FNM_MULTISHELL_PATH/bin/<node>`, then
//!   `$HOME/.local/share/fnm/current/bin/<node>` and
//!   `$HOME/Library/Caches/fnm_multishells/current/bin/<node>` - returning the
//!   first existing candidate with `NodeSource::Fnm`.
//! - `MUST` read its candidate directories from `Common::Probe::ToolInstall`,
//!   never a local list (mechanism:
//!   `ToolInstall::Query::Rows::Fn(ToolInstall::Environment::Fnm::Const)`).
//! - Refuses a missing multishell path, missing `HOME`, or missing candidates
//!   by returning `None` (mechanism: `Option` and `exists()`).
//!
//! ## Limits
//!
//! - Does not invoke fnm or read its version configuration; it checks existence
//!   only.

/// Returns the first existing fnm Node binary candidate.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {
	for Row in
		ToolInstall::Query::Rows::Fn(ToolInstall::Environment::Fnm::Const)
	{
		let Some(Directory) = ToolInstall::Query::Dir::Fn(Row) else {
			continue;
		};

		let Candidate = Directory.join(NodeExecutableName::Fn());

		if Candidate.exists() {
			return Some(ResolvedNode::ContractResolvedNode {
				Path: Candidate,
				Source: NodeSource::ContractNodeSource::Fnm,
			});
		}
	}

	None
}

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryVolta: Volta Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: resolves the `Volta`
//!   row of `Common::Probe::ToolInstall` (`VOLTA_HOME` or `$HOME/.volta`, then
//!   `bin`) and returns `<home>/bin/<node>` with `NodeSource::Volta` when the
//!   shim exists.
//! - `MUST` read its install root from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism:
//!   `ToolInstall::Query::FirstDir::Fn(ToolInstall::Environment::Volta::Const)`).
//! - Refuses a missing Volta home, missing `HOME`, or missing shim by returning
//!   `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not run Volta or read its tool configuration; it checks existence
//!   only.

/// Returns Volta's `bin/node` shim when it exists.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {
	let ShimCandidate = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::Volta::Const,
	)?
	.join(NodeExecutableName::Fn());

	if ShimCandidate.exists() {
		return Some(ResolvedNode::ContractResolvedNode {
			Path: ShimCandidate,
			Source: NodeSource::ContractNodeSource::Volta,
		});
	}

	None
}

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

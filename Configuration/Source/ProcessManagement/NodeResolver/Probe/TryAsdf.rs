//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryAsdf: asdf Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: resolves the `Asdf`
//!   row of `Common::Probe::ToolInstall` (`ASDF_DATA_DIR` or `$HOME/.asdf`,
//!   then `shims`) and returns `<data>/shims/<node>` with `NodeSource::Asdf`
//!   when the shim exists.
//! - `MUST` read its install root from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism:
//!   `ToolInstall::Query::FirstDir::Fn(ToolInstall::Environment::Asdf::Const)`).
//! - Refuses a missing data directory, missing `HOME`, or missing shim by
//!   returning `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not run the shim or resolve `.tool-versions`; it checks existence
//!   only.

/// Returns the asdf Node shim when it exists.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {
	let ShimCandidate = ToolInstall::Query::FirstDir::Fn(
		ToolInstall::Environment::Asdf::Const,
	)?
	.join(NodeExecutableName::Fn());

	if ShimCandidate.exists() {
		return Some(ResolvedNode::ContractResolvedNode {
			Path: ShimCandidate,
			Source: NodeSource::ContractNodeSource::Asdf,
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

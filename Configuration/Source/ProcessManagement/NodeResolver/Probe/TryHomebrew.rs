//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryHomebrew: Homebrew Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: checks the `Homebrew` rows of
//!   `Common::Probe::ToolInstall` (`/opt/homebrew/bin`, `/usr/local/bin`,
//!   `/home/linuxbrew/.linuxbrew/bin`) in order and returns the first existing
//!   `<dir>/<node>` with `NodeSource::Homebrew`.
//! - `MUST` read its candidate directories from `Common::Probe::ToolInstall`,
//!   never a local list (mechanism:
//!   `ToolInstall::Query::Rows::Fn(ToolInstall::Environment::Homebrew::Const)`).
//! - Refuses when none exists by returning `None` (mechanism: `exists()`).
//!
//! ## Limits
//!
//! - Does not query `brew` or consider custom Homebrew prefixes.

/// Returns the first existing Homebrew Node binary.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {

	for Row in
		ToolInstall::Query::Rows::Fn(ToolInstall::Environment::Homebrew::Const)

	{
		let Path =
			ToolInstall::Query::Dir::Fn(Row)?.join(NodeExecutableName::Fn());

		if Path.exists() {
			return Some(ResolvedNode::ContractResolvedNode {
				Path,
				Source:NodeSource::ContractNodeSource::Homebrew,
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

//! # LibraryMountain::ProcessManagement::NodeResolver::TryHomebrew: Homebrew Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: checks the `Homebrew` rows of
//!   `Common::Probe::ToolInstall` (`/opt/homebrew/bin`, `/usr/local/bin`,
//!   `/home/linuxbrew/.linuxbrew/bin`) in order and returns the first existing
//!   `<dir>/<node>` with `NodeSource::Homebrew`.
//! - `MUST` read its candidate directories from `Common::Probe::ToolInstall`,
//!   never a local list (mechanism:
//!   `ToolInstall::Rows(ToolInstall::Homebrew)`).
//! - Refuses when none exists by returning `None` (mechanism: `exists()`).
//!
//! ## Limits
//!
//! - Does not query `brew` or consider custom Homebrew prefixes.

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns the first existing Homebrew Node binary.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	for Row in ToolInstall::Rows(ToolInstall::Homebrew) {
		let Path = ToolInstall::Dir(Row)?.join(NodeExecutableName::Fn());

		if Path.exists() {
			return Some(ResolvedNode::Struct {
				Path,
				Source:NodeSource::Enum::Homebrew,
			});
		}
	}

	None
}

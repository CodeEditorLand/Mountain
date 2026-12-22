//! # LibraryMountain::ProcessManagement::NodeResolver::TryAsdf: asdf Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: resolves the `Asdf` row of
//!   `Common::Probe::ToolInstall` (`ASDF_DATA_DIR` or `$HOME/.asdf`, then
//!   `shims`) and returns `<data>/shims/<node>` with `NodeSource::Asdf` when
//!   the shim exists.
//! - `MUST` read its install root from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::FirstDir(ToolInstall::Asdf)`).
//! - Refuses a missing data directory, missing `HOME`, or missing shim by
//!   returning `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not run the shim or resolve `.tool-versions`; it checks existence
//!   only.

use Common::Probe::ToolInstall;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns the asdf Node shim when it exists.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	let ShimCandidate = ToolInstall::FirstDir(ToolInstall::Asdf)?
		.join(NodeExecutableName::Fn());

	if ShimCandidate.exists() {
		return Some(ResolvedNode::Struct {
			Path:ShimCandidate,
			Source:NodeSource::Enum::Asdf,
		});
	}

	None
}

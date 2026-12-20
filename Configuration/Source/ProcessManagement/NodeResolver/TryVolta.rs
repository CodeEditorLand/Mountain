//! # Mountain::ProcessManagement::NodeResolver::TryVolta: Volta Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: resolves `VOLTA_HOME` or
//!   `$HOME/.volta` and returns `<home>/bin/<node>` with `NodeSource::Volta`
//!   when the shim exists.
//! - Refuses a missing Volta home, missing `HOME`, or missing shim by returning
//!   `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not run Volta or read its tool configuration; it checks existence
//!   only.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns Volta's `bin/node` shim when it exists.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	let VoltaHome = std::env::var("VOLTA_HOME").ok().or_else(|| {
		std::env::var("HOME").ok().map(|H| {
			PathBuf::from(H).join(".volta").to_string_lossy().into_owned()
		})
	})?;

	let ShimCandidate =
		PathBuf::from(&VoltaHome).join("bin").join(NodeExecutableName::Fn());

	if ShimCandidate.exists() {
		return Some(ResolvedNode::Struct {
			Path:ShimCandidate,
			Source:NodeSource::Enum::Volta,
		});
	}

	None
}

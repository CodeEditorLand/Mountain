//! # Mountain::ProcessManagement::NodeResolver::TryAsdf: asdf Node probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::Struct>`: resolves `ASDF_DATA_DIR` or
//!   `$HOME/.asdf` and returns `<data>/shims/<node>` with `NodeSource::Asdf`
//!   when the shim exists.
//! - Refuses a missing data directory, missing `HOME`, or missing shim by
//!   returning `None` (mechanism: `Option`/`?` and `exists()`).
//!
//! ## Limits
//!
//! - Does not run the shim or resolve `.tool-versions`; it checks existence
//!   only.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Returns the asdf Node shim when it exists.
pub fn Fn() -> Option<ResolvedNode::Struct> {

	let AsdfDataDir = std::env::var("ASDF_DATA_DIR").ok().or_else(|| {
		std::env::var("HOME").ok().map(|H| {
			PathBuf::from(H).join(".asdf").to_string_lossy().into_owned()
		})
	})?;

	let ShimCandidate = PathBuf::from(&AsdfDataDir)
		.join("shims")
		.join(NodeExecutableName::Fn());

	if ShimCandidate.exists() {
		return Some(ResolvedNode::Struct {
			Path:ShimCandidate,
			Source:NodeSource::Enum::Asdf,
		});
	}

	None
}

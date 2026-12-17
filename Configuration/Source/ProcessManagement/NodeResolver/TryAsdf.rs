//! # Mountain::ProcessManagement::NodeResolver::TryAsdf
//!
//! ## What this is
//!
//! asdf shim lookup: `ASDF_DATA_DIR` or `~/.asdf`, probing
//! `<ASDF_DATA_DIR>/shims/<node>` (the shim resolves `.tool-versions` on every
//! call) and returning it with `NodeSource::Asdf`.
//!
//! ## What it refuses
//!
//! - No asdf data dir or shim: returns `None`.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Public entry point for this module.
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

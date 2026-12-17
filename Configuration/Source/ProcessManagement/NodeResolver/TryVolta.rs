//! # Mountain::ProcessManagement::NodeResolver::TryVolta
//!
//! ## What this is
//!
//! Volta shim lookup: `VOLTA_HOME` wins, otherwise `~/.volta`; probes
//! `<VOLTA_HOME>/bin/<node>` and returns it with `NodeSource::Volta`.
//!
//! ## What it refuses
//!
//! - No Volta home or shim: returns `None`.

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

/// Public entry point for this module.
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

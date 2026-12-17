//! # Mountain::ProcessManagement::NodeResolver::TryOverride
//!
//! ## What this is
//!
//! `Pick` env-var override: expands `~/` and returns `Some` with
//! `NodeSource::Override` when the path exists; logs a warning when it does
//! not.
//!
//! ## What it refuses
//!
//! - Unset `Pick` or non-existent path: returns `None`.

use crate::{
	ProcessManagement::NodeResolver::{ExpandHome, NodeSource, ResolvedNode},
	dev_log,
};

/// Public entry point for this module.
pub fn Fn() -> Option<ResolvedNode::Struct> {
	let Raw = std::env::var("Pick").ok()?;

	let Expanded = ExpandHome::Fn(&Raw);

	if Expanded.exists() {
		Some(ResolvedNode::Struct {
			Path:Expanded,
			Source:NodeSource::Enum::Override,
		})
	} else {
		dev_log!(
			"cocoon",
			"warn: [NodeResolver] Pick={} does not exist; ignoring",
			Raw
		);

		None
	}
}

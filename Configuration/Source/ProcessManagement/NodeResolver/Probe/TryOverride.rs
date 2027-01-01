//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryOverride: Pick override probe
//!
//! ## Contract
//!
//! - `Fn() -> Option<ResolvedNode::ContractResolvedNode>`: reads `Pick`, expands `~/` via
//!   `ExpandHome::Fn`, and returns `Some` with `NodeSource::Override` when the
//!   path exists.
//! - Refuses an unset `Pick` by returning `None` (mechanism: `Option`/`?`).
//! - Refuses a non-existent `Pick` path by logging a warning and returning
//!   `None` (mechanism: `exists()` branch).
//!
//! ## Limits
//!
//! - Does not check that the path is executable or is a Node binary.

/// Returns the `Pick` override path when it exists.
pub fn Fn() -> Option<ResolvedNode::ContractResolvedNode> {

	let Raw = Hosted::Environment::Read::String("Pick")?;

	let Expanded = ExpandHome::Fn(&Raw);

	if Expanded.exists() {
		Some(ResolvedNode::ContractResolvedNode {
			Path:Expanded,
			Source:NodeSource::ContractNodeSource::Override,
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

use crate::{
	ProcessManagement::NodeResolver::{
		Contract::{NodeSource, ResolvedNode},
		Support::ExpandHome,
	},
	dev_log,
};

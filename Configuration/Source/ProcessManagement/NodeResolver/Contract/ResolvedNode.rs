//! # LibraryMountain::ProcessManagement::NodeResolver::Contract::ResolvedNode: resolved Node result
//!
//! ## Contract
//!
//! - `ContractResolvedNode`: pairs the resolved Node executable `Path` with the
//!   `Source` probe that produced it.
//! - `MUST` carry the `NodeSource::ContractNodeSource` matching the probe that
//!   returned the path.
//!
//! ## Limits
//!
//! - Does not verify the binary runs or report a version; `QueryNodeVersion`
//!   does that separately.

#[derive(Debug, Clone)]
/// Resolved Node binary and the probe that produced it.
pub struct ContractResolvedNode {
	/// Filesystem path to the Node executable, or bare `node` for PATH lookup.
	pub Path: PathBuf,

	/// Probe that produced `Path`.
	pub Source: NodeSource::ContractNodeSource,
}

use std::path::PathBuf;

use crate::ProcessManagement::NodeResolver::Contract::NodeSource;

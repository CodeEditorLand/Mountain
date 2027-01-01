//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::Resolved: process cache
//!
//! ## Contract
//!
//! - `Const`: process-lifetime cache of the resolved Node binary.
//!
//! ## Limits
//!
//! - Private to `ResolveNodeBinary`; only `Fn::Fn` reads and sets it.

/// Process-lifetime cache of the resolved Node binary.
pub(crate) static Const: OnceLock<ResolvedNode::ContractResolvedNode> =
	OnceLock::new();

use std::sync::OnceLock;

use crate::ProcessManagement::NodeResolver::Contract::ResolvedNode;

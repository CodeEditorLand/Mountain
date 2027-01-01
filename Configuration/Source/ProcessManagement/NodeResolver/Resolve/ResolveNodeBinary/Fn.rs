//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::Fn: resolve and cache Node
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> ResolvedNode::ContractResolvedNode`: returns
//!   the cached resolution while `CachedIsUsable::Fn` holds (its binary still
//!   exists, or it is the bare `node` PATH fallback), otherwise runs
//!   `ResolveUncached::Fn` again, queries the version, logs
//!   path/source/version, runs `CheckMinMajor`, and stores the first result in
//!   `Resolved::Const`.
//!
//! ## Limits
//!
//! - Does not overwrite the first cache entry: when a vanished cached binary is
//!   re-resolved, later calls re-resolve again rather than returning the stale
//!   path.
//! - Does not fail when the binary is missing or its version is unknown; it
//!   logs `version=unknown`.

/// Returns the cached Node resolution, resolving and caching it on first call.
pub fn Fn<R: Runtime>(
	ApplicationHandle: &AppHandle<R>,
) -> ResolvedNode::ContractResolvedNode {
	if let Some(Cached) = Resolved::Const.get() {
		if CachedIsUsable::Fn(Cached) {
			return Cached.clone();
		}

		dev_log!(
			"cocoon",
			"warn: [NodeResolver] Cached Node binary {} no longer exists; \
			 re-resolving",
			Cached.Path.display()
		);
	}

	let Found = ResolveUncached::Fn(ApplicationHandle);

	match &QueryNodeVersion::Fn(&Found.Path) {
		Some(Reported) => {
			dev_log!(
				"cocoon",
				"[NodeResolver] Using: {} (source={}, version={})",
				Found.Path.display(),
				Found.Source.AsLabel(),
				Reported
			);

			CheckMinMajor::Fn(Reported);
		},

		None => {
			dev_log!(
				"cocoon",
				"[NodeResolver] Using: {} (source={}, version=unknown)",
				Found.Path.display(),
				Found.Source.AsLabel()
			);
		},
	}

	// `OnceLock::set` is benign-racy: parallel callers resolve to the same
	// value; the first store wins.
	let _ = Resolved::Const.set(Found.clone());

	Found
}

use tauri::{AppHandle, Runtime};

use super::{CachedIsUsable, Resolved};
use crate::{
	ProcessManagement::NodeResolver::{
		Contract::ResolvedNode,
		Resolve::ResolveUncached,
		Support::{CheckMinMajor, QueryNodeVersion},
	},
	dev_log,
};

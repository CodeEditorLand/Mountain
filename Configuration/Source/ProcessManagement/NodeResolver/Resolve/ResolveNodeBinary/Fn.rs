//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveNodeBinary::Fn: resolve and cache Node
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> ResolvedNode::Struct`: returns the cached
//!   resolution, otherwise runs `ResolveUncached::Fn`, queries the version,
//!   logs path/source/version, runs `CheckMinMajor`, and caches the result in
//!   `Resolved::Const`.
//!
//! ## Limits
//!
//! - Does not revalidate a cached path if the binary later disappears.
//! - Does not fail when the binary is missing or its version is unknown; it
//!   logs `version=unknown`.

/// Returns the cached Node resolution, resolving and caching it on first call.
pub fn Fn<R:Runtime>(ApplicationHandle:&AppHandle<R>) -> ResolvedNode::Struct {

	match Resolved::Const.get() {
		Some(Cached) => {
			return Cached.clone();
		},

		None => {},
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

use super::Resolved;

use crate::{
	ProcessManagement::NodeResolver::{
		Contract::ResolvedNode,
		Resolve::ResolveUncached,
		Support::{CheckMinMajor, QueryNodeVersion},
	},
	dev_log,
};

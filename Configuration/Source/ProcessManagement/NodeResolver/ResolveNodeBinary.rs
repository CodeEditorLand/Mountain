//! # Mountain::ProcessManagement::NodeResolver::ResolveNodeBinary: cached Node resolution
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> ResolvedNode::Struct`: returns the cached
//!   resolution, otherwise runs `ResolveUncached::Fn`, queries the version,
//!   logs path/source/version, runs `CheckMinMajor`, and caches the result.
//! - `MUST` store the first resolution in `Resolved` for the process lifetime.
//! - Refuses nothing locally: an unresolved chain falls back to bare `node`
//!   with `NodeSource::Path` from `ResolveUncached::Fn`.
//!
//! ## Limits
//!
//! - Does not revalidate a cached path if the binary later disappears.
//! - Does not fail when the binary is missing or its version is unknown; it
//!   logs `version=unknown`.
//!
//! Implementation detail: `Resolved` is a private process-lifetime cache used
//! only by `Fn`.

use std::sync::OnceLock;

use tauri::{AppHandle, Runtime};

use crate::{
	ProcessManagement::NodeResolver::{
		CheckMinMajor,
		QueryNodeVersion,
		ResolveUncached,
		ResolvedNode,
	},
	dev_log,
};

/// Process-lifetime cache of the resolved Node binary.
static Resolved:OnceLock<ResolvedNode::Struct> = OnceLock::new();

/// Returns the cached Node resolution, resolving and caching it on first call.
pub fn Fn<R:Runtime>(ApplicationHandle:&AppHandle<R>) -> ResolvedNode::Struct {
	match Resolved.get() {
		Some(Cached) => {
			return Cached.clone();
		},

		None => {},
	}

	let Found = ResolveUncached::Fn(ApplicationHandle);

	let Version = QueryNodeVersion::Fn(&Found.Path);

	match &Version {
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
	let _ = Resolved.set(Found.clone());

	Found
}

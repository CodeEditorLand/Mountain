//! # Mountain::ProcessManagement::NodeResolver::ResolveNodeBinary
//!
//! ## What this is
//!
//! Resolves the Node binary used to spawn Cocoon and caches it in a `OnceLock`
//! for the process lifetime; logs the resolved path/source/version and runs
//! `CheckMinMajor`.
//!
//! ## What it refuses
//!
//! - Nothing locally: an unresolved chain falls back to bare `node` for a PATH
//!   lookup at spawn time.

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

static Resolved:OnceLock<ResolvedNode::Struct> = OnceLock::new();

/// Public entry point for this module.
pub fn Fn<R:Runtime>(ApplicationHandle:&AppHandle<R>) -> ResolvedNode::Struct {
	match Resolved.get() {
		Some(Cached) => {
			return Cached.clone();
		},

		None => {},
	}

	let Resolved = ResolveUncached::Fn(ApplicationHandle);

	let Version = QueryNodeVersion::Fn(&Resolved.Path);

	match &Version {
		Some(Reported) => {
			dev_log!(
				"cocoon",
				"[NodeResolver] Using: {} (source={}, version={})",
				Resolved.Path.display(),
				Resolved.Source.AsLabel(),
				Reported
			);

			CheckMinMajor::Fn(Reported);
		},

		None => {
			dev_log!(
				"cocoon",
				"[NodeResolver] Using: {} (source={}, version=unknown)",
				Resolved.Path.display(),
				Resolved.Source.AsLabel()
			);
		},
	}

	// `OnceLock::set` is benign-racy: parallel callers resolve to the same
	// value; the first store wins.
	let _ = Resolved.set(Resolved.clone());

	Resolved
}

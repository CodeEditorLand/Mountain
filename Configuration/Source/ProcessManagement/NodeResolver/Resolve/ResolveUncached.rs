//! # LibraryMountain::ProcessManagement::NodeResolver::Resolve::ResolveUncached: Node probe ladder
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> ResolvedNode::ContractResolvedNode`: probes in
//!   order `TryOverride`, `TryShipped`, `TryFnm`, `TryVolta`, `TryAsdf`,
//!   `TryNvm`, `TryHomebrew` and returns the first `Some`.
//! - Refuses an unresolved chain by returning bare `node` with
//!   `NodeSource::ContractNodeSource::Path` and logging the fallback
//!   (mechanism: fallthrough after the `match` arms).
//!
//! ## Limits
//!
//! - Does not cache; `ResolveNodeBinary::Fn::Fn` owns the process-lifetime
//!   cache.
//! - Does not verify the chosen binary runs; each probe checks only existence.

/// Runs the Node probe ladder and returns the first hit or the PATH fallback.
pub fn Fn<R: Runtime>(
	ApplicationHandle: &AppHandle<R>,
) -> ResolvedNode::ContractResolvedNode {
	match TryOverride::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryShipped::Fn(ApplicationHandle) {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryFnm::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryVolta::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryAsdf::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryNvm::Fn::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	match TryHomebrew::Fn() {
		Some(Found) => {
			return Found;
		},

		None => {},
	}

	dev_log!(
		"cocoon",
		"[NodeResolver] No specific install found; falling back to `node` on \
		 PATH"
	);

	ResolvedNode::ContractResolvedNode {
		Path: PathBuf::from("node"),

		Source: NodeSource::ContractNodeSource::Path,
	}
}

use std::path::PathBuf;

use tauri::{AppHandle, Runtime};

use crate::{
	ProcessManagement::NodeResolver::{
		Contract::{NodeSource, ResolvedNode},
		Probe::{
			TryAsdf,
			TryFnm,
			TryHomebrew,
			TryNvm,
			TryOverride,
			TryShipped,
			TryVolta,
		},
	},
	dev_log,
};

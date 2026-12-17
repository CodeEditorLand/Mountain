//! # Mountain::ProcessManagement::NodeResolver::ResolveUncached
//!
//! ## What this is
//!
//! First-hit-wins Node lookup ladder: `TryOverride` → `TryShipped` → `TryFnm` →
//! `TryVolta` → `TryAsdf` → `TryNvm` → `TryHomebrew`.
//!
//! ## What it refuses
//!
//! - Every manager missing: falls back to `node` on PATH
//!   (`NodeSource::Enum::Path`).

use std::path::PathBuf;

use tauri::{AppHandle, Runtime};

use crate::{
	ProcessManagement::NodeResolver::{
		NodeSource,
		ResolvedNode,
		TryAsdf,
		TryFnm,
		TryHomebrew,
		TryNvm,
		TryOverride,
		TryShipped,
		TryVolta,
	},
	dev_log,
};

/// Public entry point for this module.
pub fn Fn<R:Runtime>(ApplicationHandle:&AppHandle<R>) -> ResolvedNode::Struct {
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

	match TryNvm::Fn() {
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

	ResolvedNode::Struct {
		Path:PathBuf::from("node"),

		Source:NodeSource::Enum::Path,
	}
}

//! # Mountain::ProcessManagement::NodeResolver::TryShipped
//!
//! ## What this is
//!
//! Bundled Node lookup: resolves `Resources/Node/bin/node` (or
//! `Resources/Node/node.exe` on Windows) via `BaseDirectory::Resource`, then a
//! sibling next to the executable, then the Tauri externalBin sidecar layout
//! (`node` beside the main executable), returning `NodeSource::Shipped`.
//!
//! ## What it refuses
//!
//! - None of the three layouts present: returns `None`.

use tauri::{AppHandle, Manager, Runtime, path::BaseDirectory};

use crate::ProcessManagement::NodeResolver::{NodeSource, ResolvedNode};

/// Public entry point for this module.
pub fn Fn<R:Runtime>(
	ApplicationHandle:&AppHandle<R>,
) -> Option<ResolvedNode::Struct> {
	let RelativeToResource = if cfg!(target_os = "windows") {
		"Node/node.exe"
	} else {
		"Node/bin/node"
	};

	match ApplicationHandle
		.path()
		.resolve(RelativeToResource, BaseDirectory::Resource)
	{
		Ok(Resolved) => {
			if Resolved.exists() {
				return Some(ResolvedNode::Struct {
					Path:Resolved,
					Source:NodeSource::Enum::Shipped,
				});
			}
		},

		Err(_) => {},
	}

	let ExecutablePath = std::env::current_exe().ok()?;

	let ExecutableDirectory = ExecutablePath.parent()?;

	let SiblingNode = ExecutableDirectory.join(RelativeToResource);

	if SiblingNode.exists() {
		return Some(ResolvedNode::Struct {
			Path:SiblingNode,
			Source:NodeSource::Enum::Shipped,
		});
	}

	// Tauri externalBin sidecar layout: the binary is placed directly next to
	// the main executable as `node` (not in a `Node/bin/` subdirectory).
	// Matches `externalBin: ["Binary/node"]` in tauri.conf.json.
	let SidecarName =
		if cfg!(target_os = "windows") { "node.exe" } else { "node" };

	let SidecarNode = ExecutableDirectory.join(SidecarName);

	if SidecarNode.exists() {
		return Some(ResolvedNode::Struct {
			Path:SidecarNode,
			Source:NodeSource::Enum::Shipped,
		});
	}

	None
}

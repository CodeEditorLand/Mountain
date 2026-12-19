//! # Mountain::ProcessManagement::NodeResolver::TryShipped: bundled Node probe
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> Option<ResolvedNode::Struct>`: tries the
//!   Tauri resource `Node/bin/node` (`Node/node.exe` on Windows), then the
//!   same relative path beside the executable, then a sibling `node`/`node.exe`
//!   sidecar, returning the first existing layout with `NodeSource::Shipped`.
//! - Refuses when all three layouts are missing by returning `None`
//!   (mechanism: `exists()` checks).
//!
//! ## Limits
//!
//! - Does not check the binary's version or executability.

use tauri::{AppHandle, Manager, Runtime, path::BaseDirectory};

use crate::ProcessManagement::NodeResolver::{NodeSource, ResolvedNode};

/// Returns the first existing bundled or sidecar Node binary.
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

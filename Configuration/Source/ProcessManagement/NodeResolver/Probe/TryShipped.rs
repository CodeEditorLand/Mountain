//! # LibraryMountain::ProcessManagement::NodeResolver::Probe::TryShipped: bundled Node probe
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>) -> Option<ResolvedNode::Struct>`: tries the
//!   `Shipped` resource row of `Common::Probe::ToolInstall` (`Node/bin/node`,
//!   `Node/node.exe` on Windows), then the same relative path beside the
//!   executable, then the `ExecutableRelative` sidecar (`node`/`node.exe`),
//!   returning the first existing layout with `NodeSource::Shipped`.
//! - `MUST` read its relative paths from `Common::Probe::ToolInstall`, never a
//!   local literal (mechanism: `ToolInstall::Query::ShippedResource::Fn` and
//!   `ToolInstall::Query::ShippedSidecar::Fn`).
//! - Refuses when all three layouts are missing by returning `None` (mechanism:
//!   `exists()` checks).
//!
//! ## Limits
//!
//! - Does not check the binary's version or executability.

/// Returns the first existing bundled or sidecar Node binary.
pub fn Fn<R:Runtime>(
	ApplicationHandle:&AppHandle<R>,
) -> Option<ResolvedNode::Struct> {

	let ExecutableName = NodeExecutableName::Fn();

	let RelativeToResource =
		ToolInstall::Query::ShippedResource::Fn(ExecutableName)?;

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

	let SidecarNode = ExecutableDirectory
		.join(ToolInstall::Query::ShippedSidecar::Fn(ExecutableName)?);

	if SidecarNode.exists() {
		return Some(ResolvedNode::Struct {
			Path:SidecarNode,
			Source:NodeSource::Enum::Shipped,
		});
	}

	None
}

use Common::Probe::ToolInstall;

use tauri::{AppHandle, Manager, Runtime, path::BaseDirectory};

use crate::ProcessManagement::NodeResolver::Contract::{
	NodeExecutableName,
	NodeSource,
	ResolvedNode,
};

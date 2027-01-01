//! # MountainComposition::Pipeline::Prepare_Frontend: Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// its `frontendDist`. The Tauri CLI validates the asset directory before
/// Cargo runs Mountain's build script, so the build driver prepares the
/// private frontend after Sky has built `Sky/Target`.
pub fn Fn(Root:&Path) -> Result<(), String> {

	crate::Tauri::Prepare_Frontend::Fn(Root)
		.map_err(|Cause| Cause.to_string())
}

use std::path::Path;

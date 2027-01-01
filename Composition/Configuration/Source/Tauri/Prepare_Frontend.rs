//! # MountainComposition::Tauri::Prepare_Frontend: Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// `frontendDist`. Tauri validates the asset directory before Cargo runs the
/// Mountain build script, so the CLI must prepare the private frontend after
/// Sky has built `Sky/Target` and before it starts `tauri build`. The build
/// script refreshes the same directory during compilation.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {

	Materialize_Static_Application_At(&LandRoot.join("Element/Mountain"))
}

use crate::Tauri::Materialize_Static_Application_At::Fn as Materialize_Static_Application_At;

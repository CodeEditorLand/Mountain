//! # LibraryMountain::Route::Branch::Predicate::Uses_Localhost: localhost plugin predicate

/// Whether the route needs Mountain's localhost HTTP plugin (`Shell=Tauri`
/// with `Static`, `Sky` or `Bundled` workbench); `Embedded` loads Tauri assets,
/// `Server` loads the Node server URL, and Browser/Node/Electron shells have no
/// Tauri localhost plugin.
pub fn Fn(Route:&RouteRecordRow) -> bool {

	Route.Shell == Shell::Enum::DimensionShell::Tauri
		&& matches!(
			Route.Workbench,

			Workbench::Enum::DimensionWorkbench::Static
				| Workbench::Enum::DimensionWorkbench::Sky
				| Workbench::Enum::DimensionWorkbench::Bundled
		)
}

use crate::Route::{
	Dimension::{Shell, Workbench},
	Record::RouteRecordRow,
};

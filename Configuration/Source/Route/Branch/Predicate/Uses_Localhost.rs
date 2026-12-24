//! # LibraryMountain::Route::Branch::Predicate::Uses_Localhost: localhost plugin predicate

use crate::Route::Dimension::{Shell, Workbench};
use crate::Route::Record::Struct;

/// Whether the route needs Mountain's localhost HTTP plugin (`Shell=Tauri`
/// with `Static`, `Sky` or `Bundled` workbench); `Embedded` loads Tauri assets,
/// `Server` loads the Node server URL, and Browser/Node/Electron shells have no
/// Tauri localhost plugin.
pub fn Fn(Route:&Struct) -> bool {
	Route.Shell == Shell::Enum::Enum::Tauri
		&& matches!(
			Route.Workbench,
			Workbench::Enum::Enum::Static
				| Workbench::Enum::Enum::Sky
				| Workbench::Enum::Enum::Bundled
		)
}

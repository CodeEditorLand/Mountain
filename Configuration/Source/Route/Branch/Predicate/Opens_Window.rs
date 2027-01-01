//! # LibraryMountain::Route::Branch::Predicate::Opens_Window: window predicate

/// Whether the route opens a Tauri workbench window (`Shell=Tauri` and
/// `Workbench` is not `None`; Browser/Node/Electron shells never build a Tauri
/// window).
pub fn Fn(Route: &RouteRecordRow) -> bool {
	Route.Shell == Shell::Enum::DimensionShell::Tauri
		&& Route.Workbench != Workbench::Enum::DimensionWorkbench::None
}

use crate::Route::{
	Dimension::{Shell, Workbench},
	Record::RouteRecordRow,
};

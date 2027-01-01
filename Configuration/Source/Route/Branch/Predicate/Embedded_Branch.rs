//! # LibraryMountain::Route::Branch::Predicate::Embedded_Branch: embedded workbench predicate

/// Whether the route loads the embedded Tauri asset protocol
/// (`Workbench=Embedded`).
pub fn Fn(Route: &RouteRecordRow) -> bool {
	Route.Workbench == Workbench::Enum::DimensionWorkbench::Embedded
}

use crate::Route::{Dimension::Workbench, Record::RouteRecordRow};

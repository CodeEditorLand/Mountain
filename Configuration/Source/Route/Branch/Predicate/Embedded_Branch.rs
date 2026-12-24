//! # LibraryMountain::Route::Branch::Predicate::Embedded_Branch: embedded workbench predicate

/// Whether the route loads the embedded Tauri asset protocol
/// (`Workbench=Embedded`).
pub fn Fn(Route:&Struct) -> bool {
	Route.Workbench == Workbench::Enum::Enum::Embedded
}

use crate::Route::Dimension::Workbench;
use crate::Route::Record::Struct;

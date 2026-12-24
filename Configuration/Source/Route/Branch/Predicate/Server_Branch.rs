//! # LibraryMountain::Route::Branch::Predicate::Server_Branch: server workbench predicate

use crate::Route::Dimension::Workbench;
use crate::Route::Record::Struct;

/// Whether the route launches the vanilla Node server (`Workbench=Server`).
pub fn Fn(Route:&Struct) -> bool {
	Route.Workbench == Workbench::Enum::Enum::Server
}

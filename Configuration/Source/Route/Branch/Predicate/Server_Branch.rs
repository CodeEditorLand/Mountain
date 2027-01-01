//! # LibraryMountain::Route::Branch::Predicate::Server_Branch: server workbench predicate

/// Whether the route launches the vanilla Node server (`Workbench=Server`).
pub fn Fn(Route:&RouteRecordRow) -> bool {

	Route.Workbench == Workbench::Enum::DimensionWorkbench::Server
}

use crate::Route::{Dimension::Workbench, Record::RouteRecordRow};

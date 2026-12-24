//! # LibraryMountain::Route::Branch::Predicate::Opens_Window: window predicate

use crate::Route::Dimension::{Shell, Workbench};
use crate::Route::Record::Struct;

/// Whether the route opens a Tauri workbench window (`Shell=Tauri` and
/// `Workbench` is not `None`; Browser/Node/Electron shells never build a Tauri
/// window).
pub fn Fn(Route:&Struct) -> bool {
	Route.Shell == Shell::Enum::Enum::Tauri
		&& Route.Workbench != Workbench::Enum::Enum::None
}

//! # LibraryMountain::Route::Branch::Predicate::Uses_Shims: Wind/Sky shim predicate

use crate::Route::Dimension::Workbench;
use crate::Route::Record::Struct;

/// Whether the route uses the Wind/Sky shims (static/bundled/sky/embedded
/// workbench). `Server`, `RemoteWeb` and `None` skip them.
pub fn Fn(Route:&Struct) -> bool {
	matches!(
		Route.Workbench,
		Workbench::Enum::Enum::Static
			| Workbench::Enum::Enum::Sky
			| Workbench::Enum::Enum::Bundled
			| Workbench::Enum::Enum::Embedded
	)
}

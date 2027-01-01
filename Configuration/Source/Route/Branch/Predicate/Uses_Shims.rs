//! # LibraryMountain::Route::Branch::Predicate::Uses_Shims: Wind/Sky shim predicate

/// Whether the route uses the Wind/Sky shims (static/bundled/sky/embedded
/// workbench). `Server`, `RemoteWeb` and `None` skip them.
pub fn Fn(Route:&RouteRecordRow) -> bool {

	matches!(
		Route.Workbench,

		Workbench::Enum::DimensionWorkbench::Static
			| Workbench::Enum::DimensionWorkbench::Sky
			| Workbench::Enum::DimensionWorkbench::Bundled
			| Workbench::Enum::DimensionWorkbench::Embedded
	)
}

use crate::Route::{Dimension::Workbench, Record::RouteRecordRow};

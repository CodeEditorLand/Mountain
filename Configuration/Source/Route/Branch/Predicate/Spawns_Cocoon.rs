//! # LibraryMountain::Route::Branch::Predicate::Spawns_Cocoon: Cocoon sidecar predicate

/// Whether the route spawns the Cocoon extension-host sidecar.
pub fn Fn(Route:&RouteRecordRow) -> bool {

	matches!(
		Route.ExtensionHost,

		ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
			| ExtensionHost::Enum::DimensionExtensionHost::CocoonInProcess
	)
}

use crate::Route::{Dimension::ExtensionHost, Record::RouteRecordRow};

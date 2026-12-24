//! # LibraryMountain::Route::Branch::Predicate::Spawns_Cocoon: Cocoon sidecar predicate

use crate::Route::Dimension::ExtensionHost;
use crate::Route::Record::Struct;

/// Whether the route spawns the Cocoon extension-host sidecar.
pub fn Fn(Route:&Struct) -> bool {
	matches!(
		Route.ExtensionHost,
		ExtensionHost::Enum::Enum::CocoonNode
			| ExtensionHost::Enum::Enum::CocoonInProcess
	)
}

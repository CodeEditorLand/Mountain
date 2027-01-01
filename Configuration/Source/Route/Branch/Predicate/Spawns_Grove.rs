//! # LibraryMountain::Route::Branch::Predicate::Spawns_Grove: Grove sidecar predicate

/// Whether the route spawns the Grove WASM extension-host sidecar.
pub fn Fn(Route:&RouteRecordRow) -> bool {

    matches!(
        Route.ExtensionHost,

        ExtensionHost::Enum::DimensionExtensionHost::GroveWASM
    )
}

use crate::Route::{Dimension::ExtensionHost, Record::RouteRecordRow};

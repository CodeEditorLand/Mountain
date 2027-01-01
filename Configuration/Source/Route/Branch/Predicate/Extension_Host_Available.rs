//! # LibraryMountain::Route::Branch::Predicate::Extension_Host_Available: runnable extension-host predicate

/// Whether the route's declared extension host has a runnable launch path in
/// Mountain.
///
/// Every `ExtensionHost` value (`CocoonNode`, `CocoonInProcess`, `GroveWASM`,
/// `WebWorker`, `ServerNode`, `None`) has a runtime path. `GroveWASM` now
/// launches the Grove WASM extension host via the `ExtensionHostGrove` feature.
pub fn Fn(Route:&RouteRecordRow) -> bool {

    matches!(
        Route.ExtensionHost,

        ExtensionHost::Enum::DimensionExtensionHost::CocoonNode
            | ExtensionHost::Enum::DimensionExtensionHost::CocoonInProcess
            | ExtensionHost::Enum::DimensionExtensionHost::GroveWASM
            | ExtensionHost::Enum::DimensionExtensionHost::WebWorker
            | ExtensionHost::Enum::DimensionExtensionHost::ServerNode
            | ExtensionHost::Enum::DimensionExtensionHost::None
    )
}

use crate::Route::{Dimension::ExtensionHost, Record::RouteRecordRow};

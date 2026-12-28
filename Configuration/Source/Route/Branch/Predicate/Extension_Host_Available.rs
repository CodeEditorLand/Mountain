//! # LibraryMountain::Route::Branch::Predicate::Extension_Host_Available: runnable extension-host predicate

/// Whether the route's declared extension host has a runnable launch path in
/// Mountain.
///
/// `GroveWASM` is a declared route dimension only: no Grove host binary is
/// built or launched, the Grove crate exposes no gRPC server or extension-host
/// protocol client, and Mountain has no Grove dependency or spawn path. A
/// `GroveWASM` route is therefore structurally valid but its extension host is
/// experimental/unavailable; profiles selecting it must not claim a working
/// extension host. Every other `ExtensionHost` value (`CocoonNode`,
/// `CocoonInProcess`, `WebWorker`, `ServerNode`, `None`) keeps its existing
/// runtime path.
pub fn Fn(Route:&Struct) -> bool {
	!matches!(Route.ExtensionHost, ExtensionHost::Enum::Enum::GroveWASM)
}

use crate::Route::{Dimension::ExtensionHost, Record::Struct};

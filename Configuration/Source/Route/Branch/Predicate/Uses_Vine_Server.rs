//! # LibraryMountain::Route::Branch::Predicate::Uses_Vine_Server: Vine server predicate

/// Whether the route uses the Vine gRPC server and its renderer/Cocoon channel:
/// the extension host is `CocoonNode`/`CocoonInProcess` or the transport is
/// `VinegRPC`/`VinegRPCWeb`.
///
/// This is the runtime adapter predicate for the unified core's `RouteCocoon`
/// capability. Every flavor compiles the capability; only the active route
/// starts the Vine server and offers output-channel coalescing to it.
pub fn Fn(Route:&RouteRecordRow) -> bool {

	super::Spawns_Cocoon::Fn(Route) || super::Uses_gRPC_Renderer::Fn(Route)
}

use crate::Route::Record::RouteRecordRow;

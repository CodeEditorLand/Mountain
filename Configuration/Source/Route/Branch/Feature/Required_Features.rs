//! # LibraryMountain::Route::Branch::Feature::Required_Features: route feature gates

/// Cargo features a build must enable to serve `Route`'s branches.
///
/// Maps the route's runtime decisions onto the `Route*` compilation gates so a
/// build-matrix profile can pass exactly the features its route executes:
/// `Server_Branch` → `RouteServer`, `Opens_Window` → `RouteWindow`,
/// `Embedded_Branch` → `RouteEmbedded`, `Uses_Channel_Server` → `RouteIPC`,
/// `Spawns_Cocoon` or `Uses_gRPC_Renderer` → `RouteCocoon`.
pub fn Fn(Route: &RouteRecordRow) -> Vec<&'static str> {
	let mut Features: Vec<&'static str> = Vec::new();

	if Server_Branch::Fn(Route) {
		Features.push("RouteServer");
	}

	if Opens_Window::Fn(Route) {
		Features.push("RouteWindow");
	}

	if Embedded_Branch::Fn(Route) {
		Features.push("RouteEmbedded");
	}

	if Uses_Channel_Server::Fn(Route) {
		Features.push("RouteIPC");
	}

	if Spawns_Cocoon::Fn(Route) || Uses_gRPC_Renderer::Fn(Route) {
		Features.push("RouteCocoon");
	}

	use crate::Route::Branch::Predicate::{
		Embedded_Branch,
		Opens_Window,
		Server_Branch,
		Spawns_Cocoon,
		Uses_Channel_Server,
		Uses_gRPC_Renderer,
	};

	Features
}

use crate::Route::Record::RouteRecordRow;

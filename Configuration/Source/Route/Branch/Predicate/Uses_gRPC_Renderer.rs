//! # LibraryMountain::Route::Branch::Predicate::Uses_gRPC_Renderer: gRPC renderer predicate

/// Whether the route's renderer uses Vine's `RendererService` gRPC transport.
pub fn Fn(Route: &RouteRecordRow) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::DimensionTransportEnum::VinegRPC
			| Transport::Enum::DimensionTransportEnum::VinegRPCWeb
	)
}

use crate::Route::{Dimension::Transport, Record::RouteRecordRow};

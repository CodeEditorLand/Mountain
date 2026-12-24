//! # LibraryMountain::Route::Branch::Predicate::Uses_Grpc_Renderer: gRPC renderer predicate

/// Whether the route's renderer uses Vine's `RendererService` gRPC transport.
pub fn Fn(Route:&Struct) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::Enum::VineGRPC | Transport::Enum::Enum::VineGRPCWeb
	)
}

use crate::Route::Dimension::Transport;
use crate::Route::Record::Struct;

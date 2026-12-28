//! # LibraryMountain::Route::Branch::Predicate::Uses_gRPC_Renderer: gRPC renderer predicate

/// Whether the route's renderer uses Vine's `RendererService` gRPC transport.
pub fn Fn(Route:&Struct) -> bool {

	matches!(
		Route.Transport,

		Transport::Enum::Enum::VinegRPC | Transport::Enum::Enum::VinegRPCWeb
	)
}

use crate::Route::{Dimension::Transport, Record::Struct};
